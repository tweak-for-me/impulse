use std::{
    path::PathBuf,
    sync::atomic::{AtomicI32, AtomicU32},
    thread,
    time::Instant,
};

use futures::FutureExt;

use super::*;
use crate::table::for_ce;

/// Where CE writes in this test's process.
static NUMBER: AtomicI32 = AtomicI32::new(5);
static FLOAT: AtomicU32 = AtomicU32::new(0);

/// Ours: this process's two values (the first with set, increase and decrease hotkeys), a hook that allocates the
/// value under it, a hook whose code is nowhere, and two groups that switch their hooks along: one fine, one not.
pub(crate) fn own_table(number: &AtomicI32, float: &AtomicU32) -> ForCe {
    let (number, float) = (number.as_ptr() as usize, float.as_ptr() as usize);
    let hotkey = |action: &str, value: u32, id: u32| {
        format!(
            "<Hotkey><Action>{action}</Action><Keys><Key>17</Key><Key>{}</Key></Keys><Value>{value}</Value><ID>{id}</ID></Hotkey>",
            112 + id
        )
    };
    let hotkeys = [hotkey("Set Value", 7, 0), hotkey("Increase Value", 2, 1), hotkey("Decrease Value", 1, 2)].concat();
    for_ce(&format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<CheatTable CheatEngineTableVersion="45">
  <CheatEntries>
    <CheatEntry><ID>10</ID><Description>"Number"</Description><VariableType>4 Bytes</VariableType><Address>{number:X}</Address><Hotkeys>{hotkeys}</Hotkeys></CheatEntry>
    <CheatEntry><ID>11</ID><Description>"Float"</Description><VariableType>Float</VariableType><Address>{float:X}</Address></CheatEntry>
    <CheatEntry>
      <ID>20</ID><Description>"Hook"</Description><VariableType>Auto Assembler Script</VariableType>
      <AssemblerScript>[ENABLE]
alloc(impulsetest,4)
registersymbol(impulsetest)
impulsetest:
dd 0
[DISABLE]
unregistersymbol(impulsetest)
dealloc(impulsetest)
</AssemblerScript>
      <CheatEntries>
        <CheatEntry><ID>21</ID><Description>"Hooked"</Description><VariableType>4 Bytes</VariableType><Address>impulsetest</Address></CheatEntry>
      </CheatEntries>
    </CheatEntry>
    <CheatEntry>
      <ID>30</ID><Description>"Missing"</Description><VariableType>Auto Assembler Script</VariableType>
      <AssemblerScript>[ENABLE]
aobscanmodule(impulsenothere,$process,DE AD BE EF 13 37 C0 DE 99 88 77 66)
registersymbol(impulsenothere)
[DISABLE]
unregistersymbol(impulsenothere)
</AssemblerScript>
    </CheatEntry>
    <CheatEntry>
      <ID>40</ID><Description>"Group"</Description><Options moActivateChildrenAsWell="1"/><GroupHeader>1</GroupHeader>
      <CheatEntries>
        <CheatEntry>
          <ID>41</ID><Description>"Grouped"</Description><VariableType>Auto Assembler Script</VariableType>
          <AssemblerScript>[ENABLE]
alloc(impulsegroup,4)
registersymbol(impulsegroup)
impulsegroup:
dd 0
[DISABLE]
unregistersymbol(impulsegroup)
dealloc(impulsegroup)
</AssemblerScript>
          <CheatEntries>
            <CheatEntry><ID>42</ID><Description>"In group"</Description><VariableType>4 Bytes</VariableType><Address>impulsegroup</Address></CheatEntry>
          </CheatEntries>
        </CheatEntry>
      </CheatEntries>
    </CheatEntry>
    <CheatEntry>
      <ID>50</ID><Description>"Broken group"</Description><Options moActivateChildrenAsWell="1"/><GroupHeader>1</GroupHeader>
      <CheatEntries>
        <CheatEntry>
          <ID>51</ID><Description>"Missing too"</Description><VariableType>Auto Assembler Script</VariableType>
          <AssemblerScript>[ENABLE]
aobscanmodule(impulsenothere2,$process,DE AD BE EF 13 37 C0 DE 99 88 77 66)
registersymbol(impulsenothere2)
[DISABLE]
unregistersymbol(impulsenothere2)
</AssemblerScript>
        </CheatEntry>
      </CheatEntries>
    </CheatEntry>
  </CheatEntries>
</CheatTable>
"#
    ))
    .unwrap()
}

/// As `a_table_loads_without_a_game_in_two_engines_at_once`; CE opens this test's process.
#[test]
#[ignore = "starts Cheat Engine"]
fn a_table_sets_this_process_and_ends_switched_off() {
    let folder = PathBuf::from(env::var("IMPULSE_CE").expect("IMPULSE_CE: a CE folder of ours"));
    let float = || f32::from_bits(FLOAT.load(Ordering::SeqCst));
    async_io::block_on(async {
        let engine = Engine::start(&folder).await.unwrap();
        engine.open(process::id()).await.unwrap();
        engine.load(own_table(&NUMBER, &FLOAT)).await.unwrap();

        assert!(engine.write(10, Write::Text("42")).await.unwrap());
        assert!(engine.write(11, Write::Number(1.5)).await.unwrap());
        assert_eq!((NUMBER.load(Ordering::SeqCst), float()), (42, 1.5));
        engine.hotkey(10, 0).await.unwrap();
        assert_eq!(NUMBER.load(Ordering::SeqCst), 7, "a hotkey CE ignores still runs when asked");
        engine.hotkey(10, 1).await.unwrap();
        engine.hotkey(10, 2).await.unwrap();
        assert_eq!(NUMBER.load(Ordering::SeqCst), 8, "steps from the value in the process");

        assert!(!engine.write(21, Write::Text("3")).await.unwrap(), "no address before its hook");
        engine.switch(20, true).await.unwrap();
        assert!(engine.write(21, Write::Text("3")).await.unwrap());

        let started = Instant::now();
        let missing = engine.switch(30, true).await.unwrap_err();
        println!("a missing hook: {missing:#} in {:?}", started.elapsed());

        // A group is one toggle: its hooks come on with it or it fails, and go off with it though CE would leave them.
        engine.switch(40, true).await.unwrap();
        assert!(engine.write(42, Write::Text("1")).await.unwrap(), "its hook on along");
        engine.switch(40, false).await.unwrap();
        assert!(!engine.write(42, Write::Text("1")).await.unwrap(), "and off along");
        let broken = engine.switch(50, true).await.unwrap_err();
        assert!(format!("{broken:#}").contains("Missing too"), "{broken:#}");

        // Given up midway, a write still lands; its answer is read before the next request's.
        assert!(engine.write(10, Write::Text("9")).now_or_never().is_none());
        engine.switch(10, true).await.unwrap();
        NUMBER.store(1, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(500));
        assert_eq!(NUMBER.load(Ordering::SeqCst), 9, "frozen");

        engine.stop().await.unwrap();
        NUMBER.store(1, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(500));
        assert_eq!(NUMBER.load(Ordering::SeqCst), 1, "unfrozen by the stop");
        assert!(engine.write(10, Write::Number(2.)).await.is_err(), "nothing after the stop");
        engine.stop().await.unwrap();
    });
}

/// Ours, written for the test: a group that switches its children, a hook with hotkeys, a value with a list, a script
/// with Lua, and the table's own script, which would add a record if CE ran it.
pub(crate) const TABLE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<CheatTable CheatEngineTableVersion="999">
  <CheatEntries>
    <CheatEntry>
      <ID>1</ID>
      <Description>"Player"</Description>
      <Options moActivateChildrenAsWell="1" moDeactivateChildrenAsWell="1"/>
      <GroupHeader>1</GroupHeader>
      <CheatEntries>
        <CheatEntry>
          <ID>2</ID>
          <Description>"God mode"</Description>
          <VariableType>Auto Assembler Script</VariableType>
          <AssemblerScript>[ENABLE]
[DISABLE]
</AssemblerScript>
          <Hotkeys>
            <Hotkey>
              <Action>Toggle Activation</Action>
              <Keys><Key>16</Key><Key>49</Key></Keys>
              <ID>0</ID>
            </Hotkey>
          </Hotkeys>
          <CheatEntries>
            <CheatEntry>
              <ID>3</ID>
              <Description>"Speed"</Description>
              <ShowAsSigned>1</ShowAsSigned>
              <VariableType>4 Bytes</VariableType>
              <Address>speed</Address>
              <DropDownList DescriptionOnly="1" DisplayValueAsItem="1">1:Normal
2:Fast
</DropDownList>
              <Hotkeys>
                <Hotkey>
                  <Action>Set Value</Action>
                  <Keys><Key>104</Key></Keys>
                  <Value>2</Value>
                  <ID>4</ID>
                  <Description>Go fast</Description>
                </Hotkey>
              </Hotkeys>
            </CheatEntry>
          </CheatEntries>
        </CheatEntry>
      </CheatEntries>
    </CheatEntry>
    <CheatEntry>
      <ID>5</ID>
      <Description>"Compact view"</Description>
      <VariableType>Auto Assembler Script</VariableType>
      <AssemblerScript>{$lua}
if syntaxcheck then return end
[ENABLE]
[DISABLE]
</AssemblerScript>
      <Hotkeys>
        <Hotkey>
          <Action>Toggle Activation</Action>
          <Keys/>
          <ID>0</ID>
        </Hotkey>
      </Hotkeys>
    </CheatEntry>
  </CheatEntries>
  <LuaScript>getAddressList().createMemoryRecord().Description = "the table's Lua ran"
</LuaScript>
</CheatTable>
"#;

/// Needs our copy of a CE install (7.7) in `IMPULSE_CE`, its `autorun` free of CE's own scripts (`ceshare.lua` asks a
/// question no one sees).
#[test]
#[ignore = "starts Cheat Engine"]
fn a_table_loads_without_a_game_in_two_engines_at_once() {
    let folder = PathBuf::from(env::var("IMPULSE_CE").expect("IMPULSE_CE: a CE folder of ours"));
    async_io::block_on(async {
        let (first, second) = future::join(Engine::start(&folder), Engine::start(&folder)).await;
        let (first, second) = (first.unwrap(), second.unwrap());
        let records = first.load(for_ce(TABLE).unwrap()).await.unwrap();
        assert_eq!(second.load(for_ce(TABLE).unwrap()).await.unwrap().len(), records.len(), "a second CE runs beside the first");

        let names: Vec<&str> = records.iter().map(|record| record.name.as_str()).collect();
        assert_eq!(names, ["Player", "God mode", "Speed", "Compact view"], "the table's own Lua never ran");
        let [player, god, speed, compact] = &records[..] else { unreachable!() };
        assert!(player.group && player.hook && player.switches && !player.hides && player.parent.is_none());
        assert_eq!((god.kind.as_str(), god.parent, god.hook, god.switches), ("vtAutoAssembler", Some(1), true, false));
        assert_eq!((god.hotkeys[0].action.as_str(), &god.hotkeys[0].keys[..]), ("mrhToggleActivation", &[16, 49][..]));
        assert_eq!((speed.kind.as_str(), speed.parent, speed.signed), ("vtDword", Some(2), true));
        let choices: Vec<(&str, &str)> = speed.choices.iter().map(|choice| (choice.value.as_str(), choice.name.as_str())).collect();
        assert_eq!(choices, [("1", "Normal"), ("2", "Fast")]);
        let hotkey = &speed.hotkeys[0];
        assert_eq!((hotkey.id, hotkey.action.as_str(), hotkey.value.as_str(), hotkey.name.as_str()), (4, "mrhSetValue", "2", "Go fast"));
        assert!(compact.lua && !god.lua);
        assert!(compact.hotkeys.iter().all(|hotkey| hotkey.keys.is_empty()), "an unbound hotkey has no keys");
    });
}
