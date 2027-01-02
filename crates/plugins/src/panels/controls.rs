//! What a press changes: buttons, and the controls that hold a value.

use anyhow::{Context, Result, bail, ensure};
use model::panels::{Button, Choice, Control, Empty, Kind, Listed, Look, Options, Press, Range, Typed};
use serde_json::Value;

use super::{
    Parser,
    expr::{field, whole_path},
    fields::{Fields, identifier},
    said,
};

pub(super) const MAX_INPUTS: usize = 16;
const MAX_SELECT: usize = 200;

impl Parser {
    pub(super) fn press(&mut self, fields: &mut Fields, row: bool) -> Result<Option<Press>> {
        let press = fields.identifier("action")?.map(|action| {
            Ok(Press {
                action,
                value: self.optional(fields, "value", row)?,
                disabled: self.flag(fields, "disabled", row)?,
                reason: self.optional(fields, "reason", row)?,
            })
        });
        press.transpose()
    }

    pub(super) fn button(&mut self, fields: &mut Fields, row: bool) -> Result<Button> {
        const LOOKS: [(&str, Look); 3] = [("main", Look::Main), ("usual", Look::Usual), ("quiet", Look::Quiet)];

        let button = Button {
            press: self.press(fields, row)?.context("action is missing")?,
            label: self.optional(fields, "label", row)?,
            icon: fields.glyph("icon")?,
            alt: self.optional(fields, "alt", row)?,
            look: fields.choice("look", Look::Usual, &LOOKS)?,
            bad: fields.choice("tone", false, &[("normal", false), ("bad", true)])?,
            busy: self.flag(fields, "busy", row)?,
        };
        let named = button.label.as_ref().or(button.alt.as_ref()).is_some_and(said);
        ensure!(named && (button.label.is_some() || button.icon.is_some()), "a button has a label, or an icon and its alt");
        Ok(button)
    }

    /// One of a card of words: an empty place, a callout.
    pub(super) fn inner_button(&mut self, value: Value) -> Result<Button> {
        let mut fields = Fields::new(value, "a button")?;
        let button = self.button(&mut fields, false)?;
        fields.end("a button")?;
        Ok(button)
    }

    pub(super) fn empty(&mut self, fields: &mut Fields) -> Result<Empty> {
        let buttons = match fields.optional("actions") {
            None => vec![],
            Some(Value::Array(actions)) if (1..=2).contains(&actions.len()) => {
                actions.into_iter().map(|action| self.inner_button(action)).collect::<Result<_>>().context("in actions")?
            }
            Some(_) => bail!("actions is one or two buttons"),
        };
        Ok(Empty {
            icon: fields.glyph("icon")?,
            title: self.needed(fields, "title", false)?,
            text: self.optional(fields, "text", false)?,
            buttons,
        })
    }

    pub(super) fn control(&mut self, kind: &str, fields: &mut Fields, row: bool) -> Result<Control> {
        let action = fields.identifier("action")?;
        let (label, hint) = (self.optional(fields, "label", row)?, self.optional(fields, "hint", row)?);
        let kind = match kind {
            "toggle" => Kind::Toggle,
            "slider" => Kind::Slider(self.range(fields, row)?),
            "steps" => Kind::Steps(self.range(fields, row)?),
            "tabs" => Kind::Tabs(self.options(fields, 2, 8, row)?),
            "segmented" => Kind::Segmented(self.options(fields, 2, 5, row)?),
            "select" => {
                Kind::Select { options: self.options(fields, 1, MAX_SELECT, row)?, placeholder: self.optional(fields, "placeholder", row)? }
            }
            _ => {
                self.inputs += 1;
                ensure!(self.inputs <= MAX_INPUTS, "a view has at most {MAX_INPUTS} inputs");
                const TYPES: [(&str, Typed); 3] = [("text", Typed::Text), ("number", Typed::Number), ("search", Typed::Search)];
                Kind::Input {
                    typed: fields.choice("type", Typed::Text, &TYPES)?,
                    placeholder: self.optional(fields, "placeholder", false)?,
                    error: self.optional(fields, "error", false)?,
                    limit: fields.whole("limit", 200, 1000)? as u16,
                }
            }
        };
        let kept = !row && matches!(kind, Kind::Tabs(_) | Kind::Segmented(_) | Kind::Select { .. } | Kind::Input { .. });
        ensure!(action.is_some() || kept, "action is missing");
        let value = match kind {
            Kind::Toggle => Some(self.flag(fields, "value", row)?.context("value is missing")?),
            Kind::Slider(_) | Kind::Steps(_) => Some(self.number(fields, "value", row)?.context("value is missing")?),
            _ => self.optional(fields, "value", row)?,
        };
        let (disabled, reason) = (self.flag(fields, "disabled", row)?, self.optional(fields, "reason", row)?);
        Ok(Control { action, label, hint, value, disabled, reason, kind })
    }

    fn range(&mut self, fields: &mut Fields, row: bool) -> Result<Range> {
        let mut bound = |key: &str| self.number(fields, key, row)?.with_context(|| format!("{key} is missing"));
        let (min, max, step) = (bound("min")?, bound("max")?, bound("step")?);
        Ok(Range { min, max, step, unit: self.optional(fields, "unit", row)? })
    }

    /// Written out, or rows of a topic by their fields.
    fn options(&mut self, fields: &mut Fields, least: usize, most: usize, row: bool) -> Result<Options> {
        match fields.take("options")? {
            Value::Array(choices) => {
                ensure!((least..=most).contains(&choices.len()), "options is {least} to {most} choices");
                Ok(Options { said: self.choices(choices, row)?, read: None, most })
            }
            value => {
                let mut fields = Fields::new(value, "options")?;
                let said = match fields.optional("first") {
                    Some(Value::Array(first)) if first.len() < most => self.choices(first, row)?,
                    Some(_) => bail!("first is a list of fewer than {most} choices"),
                    None => Vec::new(),
                };
                let read = Listed {
                    items: whole_path(self.needed(&mut fields, "items", row)?)?,
                    id: field(fields.take("id")?)?,
                    label: field(fields.take("label")?)?,
                    count: fields.optional("count").map(field).transpose()?,
                };
                fields.end("options")?;
                Ok(Options { said, read: Some(read), most })
            }
        }
    }

    fn choices(&mut self, choices: Vec<Value>, row: bool) -> Result<Vec<Choice>> {
        let mut ids = std::collections::HashSet::new();
        let choice = |value| {
            let mut fields = Fields::new(value, "an option")?;
            let id = identifier(fields.take("id")?, "id")?;
            ensure!(ids.insert(id.clone()), "two options have the id {id}");
            let (label, count) = (self.needed(&mut fields, "label", row)?, self.optional(&mut fields, "count", row)?);
            fields.end("an option")?;
            Ok(Choice { id, label, count })
        };
        choices.into_iter().map(choice).collect::<Result<_>>().context("in options")
    }
}
