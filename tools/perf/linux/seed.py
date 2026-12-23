"""A Wine prefix with a generated Steam library and an Impulse that has been started before: seed.py <prefix> <games> <game.exe>."""
import json, pathlib, shutil, subprocess, sys

prefix, count, exe = pathlib.Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
steam = prefix / 'drive_c/steam'
apps = steam / 'steamapps'
(apps / 'common').mkdir(parents=True, exist_ok=True)
(apps / 'libraryfolders.vdf').write_text('"libraryfolders"\n{\n "0" { "path" "C:\\\\steam" }\n}\n')
for n in range(count):
    app, folder = 100_000 + n, f'Game{n}'
    (apps / 'common' / folder).mkdir(exist_ok=True)
    (apps / f'appmanifest_{app}.acf').write_text(
        f'"AppState"\n{{\n "appid" "{app}"\n "name" "Generated Game Number {n:05}"\n "StateFlags" "4"\n "installdir" "{folder}"\n "buildid" "1"\n}}\n')
shutil.copy(exe, apps / 'common/Game0/game.exe')
subprocess.run(['wine', 'reg', 'add', r'HKCU\Software\Valve\Steam', '/v', 'SteamPath', '/t', 'REG_SZ', '/d', r'C:\steam', '/f'], check=True, stdout=subprocess.DEVNULL)
data = next((prefix / 'drive_c/users').glob('*/AppData/Local')) / 'Impulse'
data.mkdir(exist_ok=True)
settings = {'version': 2, 'disclaimer_seen': True, 'accounts_agreed': [], 'no_update_check': True, 'language': 'en', 'map_tour_seen': True}
(data / 'settings.json').write_text(json.dumps(settings))
print(data)
