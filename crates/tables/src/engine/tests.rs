use std::path::PathBuf;

use super::*;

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
        assert!(first.load("<html/>").await.is_err());
        let records = first.load(TABLE).await.unwrap();
        assert_eq!(second.load(TABLE).await.unwrap().len(), records.len(), "a second CE runs beside the first");

        let names: Vec<&str> = records.iter().map(|record| record.name.as_str()).collect();
        assert_eq!(names, ["Player", "God mode", "Speed", "Compact view"], "the table's own Lua never ran");
        let [player, god, speed, compact] = &records[..] else { unreachable!() };
        assert!(player.group && player.options.contains("moActivateChildrenAsWell") && player.parent.is_none());
        assert_eq!((god.kind.as_str(), god.parent), ("vtAutoAssembler", Some(1)));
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
