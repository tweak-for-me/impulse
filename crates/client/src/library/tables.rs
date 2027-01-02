//! Data projections for the uniform list. Build on a worker when imports, selections or games change.

use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
};

use model::{
    Imported, Ref, SourceId, Trust,
    discovery::{Entry, compact},
};

use super::{Game, GameId, GroupId, Holds, TableGroups};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Name,
    Mods,
    Code,
    UsedBy,
    #[default]
    Imported,
}

#[derive(Clone, Debug)]
pub struct UsedBy {
    pub id: GameId,
    pub name: Arc<str>,
    pub current: bool,
}

#[derive(Debug)]
pub struct Table {
    pub id: Ref,
    pub name: Arc<str>,
    pub filename: Arc<str>,
    /// Only present when Show the file can reveal the original.
    pub file: Option<PathBuf>,
    pub mods: u32,
    pub code: Option<Trust>,
    pub imported: Option<u64>,
    pub group: Option<GroupId>,
    pub games: Vec<UsedBy>,
    pub in_use: bool,
    pub running: bool,
    pub reading: bool,
    name_key: String,
    search: String,
    compact: [String; 2],
}

impl Table {
    fn named(&self, game: &str) -> bool {
        !game.is_empty() && self.compact.iter().any(|name| name.contains(game))
    }

    fn compare(&self, other: &Self, column: Column) -> Ordering {
        let trust = |code| match code {
            None => 0,
            Some(Trust::Trusted) => 2,
            _ => 1,
        };
        let used = |table: &Self| (table.games.len(), table.in_use);
        match column {
            Column::Name => self.name_key.cmp(&other.name_key),
            Column::Mods => self.mods.cmp(&other.mods),
            Column::Code => trust(self.code).cmp(&trust(other.code)),
            Column::UsedBy => {
                used(self).cmp(&used(other)).then_with(|| self.games.iter().map(|g| &g.name).cmp(other.games.iter().map(|g| &g.name)))
            }
            Column::Imported => self.imported.cmp(&other.imported),
        }
        .then_with(|| self.name_key.cmp(&other.name_key))
        .then_with(|| self.id.source().as_str().cmp(other.id.source().as_str()))
        .then_with(|| self.id.id().cmp(other.id.id()))
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum Section {
    Named,
    Group(Option<GroupId>),
    Plugin(model::SourceId),
}

#[derive(Debug)]
pub struct Heading {
    pub id: Section,
    /// None for the translated With its name and No group headings.
    pub name: Option<Arc<str>>,
    pub game: Option<GameId>,
    pub folded: bool,
    pub running: bool,
    pub total: usize,
    pub matched: usize,
}

pub enum Row {
    Heading(Heading),
    Table(Arc<Table>),
    Plugin(Arc<Entry>),
}

#[derive(Default)]
pub struct TableList {
    pub rows: Vec<Row>,
    /// All matching local ids in display order, including folded rows.
    pub matches: Vec<Ref>,
    pub pack_matches: Vec<Ref>,
    pub total: usize,
}

#[derive(Default)]
pub struct TableIndex {
    groups: TableGroups,
    tables: HashMap<Ref, Arc<Table>>,
    newest: Vec<Arc<Table>>,
}

impl TableIndex {
    /// Blocking: checks the original paths once. O(games + links + tables log tables).
    pub fn new(imports: &[Imported], groups: &TableGroups, games: &[Arc<Game>], holds: &Holds, reading: &HashSet<Ref>) -> Self {
        let mut used = HashMap::<&Ref, Vec<UsedBy>>::new();
        for game in games {
            for tab in &game.tabs {
                for choice in tab.choices().filter(|choice| choice.record.is_none()) {
                    let id = &choice.offer.id;
                    let current = tab.current.as_ref().is_some_and(|c| c.offer.id == *id);
                    used.entry(id).or_default().push(UsedBy { id: game.id.clone(), name: game.name.clone(), current });
                }
            }
        }
        let mut tables = HashMap::with_capacity(imports.len());
        for import in imports.iter().filter(|i| i.asset.is_none()) {
            let id = &import.offer.id;
            let group = groups.of(id);
            let owner = group.and_then(|id| groups.get(id)?.game.as_ref());
            let games = used.remove(id).unwrap_or_default();
            let in_use = games.iter().any(|game| game.current && owner.is_none_or(|id| game.id == *id));
            let name_key = import.name.to_lowercase();
            let mut search = format!("{name_key}\n{}", import.filename.to_lowercase());
            for game in &games {
                search.push('\n');
                search.push_str(&game.name.to_lowercase());
            }
            let table = Table {
                id: id.clone(),
                name: import.name.as_str().into(),
                filename: import.filename.as_str().into(),
                file: import.file.clone().filter(|file| file.is_file()),
                mods: import.offer.cheats,
                code: import.code.as_ref().map(|code| code.trust),
                imported: import.imported,
                group,
                games,
                in_use,
                running: holds.holds_trainer(id),
                reading: reading.contains(id),
                name_key,
                search,
                compact: [compact(&import.name), compact(&import.filename)],
            };
            tables.insert(id.clone(), Arc::new(table));
        }
        let mut newest: Vec<_> = tables.values().cloned().collect();
        newest.sort_unstable_by(|a, b| b.compare(a, Column::Imported));
        Self { groups: groups.clone(), tables, newest }
    }

    pub fn len(&self) -> usize {
        self.tables.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tables.is_empty()
    }

    pub fn get(&self, id: &Ref) -> Option<&Arc<Table>> {
        self.tables.get(id)
    }

    /// Compute once per open game; the page takes the first three, the select can use all.
    pub fn named(&self, game: &str) -> Vec<Arc<Table>> {
        let game = compact(game);
        self.newest.iter().filter(|t| t.named(&game)).cloned().collect()
    }

    /// Rebuild only for input changes. `choose` promotes matching names without duplicating them.
    pub fn list(&self, query: &str, column: Column, descending: bool, choose: Option<&str>, plugins: &[Entry]) -> TableList {
        let query = query.trim().to_lowercase();
        let game = choose.map(compact).unwrap_or_default();
        let mut list = TableList { total: self.tables.len(), ..Default::default() };
        let mut sections = HashMap::<Section, Vec<&Arc<Table>>>::new();
        for table in &self.newest {
            let id = if table.named(&game) { Section::Named } else { Section::Group(table.group) };
            sections.entry(id).or_default().push(table);
        }
        let mut groups: Vec<_> = self.groups.iter().collect();
        groups.sort_by_cached_key(|(id, g)| (g.name.to_lowercase(), *id));
        let order =
            [Section::Named].into_iter().chain(groups.into_iter().map(|(id, _)| Section::Group(Some(id)))).chain([Section::Group(None)]);
        for id in order {
            let mut rows = sections.remove(&id).unwrap_or_default();
            let total = rows.len();
            let running = rows.iter().any(|row| row.running);
            rows.retain(|row| row.search.contains(&query));
            if rows.is_empty() && (!query.is_empty() || choose.is_some() || !matches!(id, Section::Group(Some(_)))) {
                continue;
            }
            let (name, game, folded) = match &id {
                Section::Group(Some(id)) => {
                    let group = self.groups.get(*id).unwrap();
                    (Some(Arc::from(group.name.as_str())), group.game.clone(), group.folded)
                }
                Section::Group(None) => (None, None, self.groups.no_group_folded),
                _ => (None, None, false),
            };
            if id != Section::Named && (column != Column::Imported || !descending) {
                rows.sort_unstable_by(|a, b| if descending { b.compare(a, column) } else { a.compare(b, column) });
            }
            let folded = folded && query.is_empty();
            list.rows.push(Row::Heading(Heading { id, name, game, folded, total, matched: rows.len(), running }));
            list.matches.extend(rows.iter().map(|row| row.id.clone()));
            if !folded {
                list.rows.extend(rows.into_iter().cloned().map(Row::Table));
            }
        }
        if choose.is_some() {
            list.plugins(plugins, &query);
        }
        list
    }
}

impl TableList {
    fn plugins(&mut self, plugins: &[Entry], query: &str) {
        let mut totals = HashMap::<&SourceId, usize>::new();
        for entry in plugins {
            *totals.entry(entry.id.source()).or_default() += 1;
        }
        let mut offers: Vec<_> = plugins
            .iter()
            .filter(|entry| {
                [entry.name.as_ref(), entry.filename(), entry.game.as_deref().unwrap_or_default()]
                    .iter()
                    .any(|name| name.to_lowercase().contains(query))
            })
            .collect();
        offers.sort_by_cached_key(|entry| (entry.host.to_lowercase(), entry.id.source().as_str().to_owned(), entry.name.to_lowercase()));
        for rows in offers.chunk_by(|a, b| a.id.source() == b.id.source()) {
            let first = rows[0];
            self.rows.push(Row::Heading(Heading {
                id: Section::Plugin(first.id.source().clone()),
                name: Some(first.host.clone()),
                game: None,
                folded: false,
                running: false,
                matched: rows.len(),
                total: totals[first.id.source()],
            }));
            self.pack_matches.extend(rows.iter().map(|entry| entry.id.clone()));
            self.rows.extend(rows.iter().map(|entry| Row::Plugin(Arc::new((*entry).clone()))));
        }
    }
}
