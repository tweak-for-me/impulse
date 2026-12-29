"""The app's own files for a run in Proton: prep.py <docks shown, by comma>."""
import json, os, pathlib, sys
data = pathlib.Path(os.environ['WINEPREFIX'], 'drive_c/users/steamuser/AppData/Local/Impulse')
settings = {'version': 2, 'disclaimer_seen': True, 'accounts_agreed': [], 'no_update_check': True, 'language': 'en', 'map_tour_seen': True, 'overlay_in_game': True}
# The pins in the game's world: WORLD='{"radius": 400, "most": 100}'.
settings['world'] = json.loads(os.environ.get('WORLD', '{}'))
(data / 'settings.json').write_text(json.dumps(settings))
(data / 'docks.json').write_text(json.dumps([{'id': dock, 'shown': True} for dock in sys.argv[1].split(',') if dock]))
for name in ('games.json', 'window.json', 'minimap.json', 'map.json', 'player.json', 'selection.json'):
    (data / name).unlink(missing_ok=True)
# Else the notice of what is new opens over all: the counted build is no release.
(data / 'update.json').write_text(json.dumps({'version': 2, 'shown': '99.0.0'}))
# A map of the user's own, not begun yet.
own = data / 'own-maps.json'
own.unlink(missing_ok=True)
if os.environ.get('OWN'):
    own.write_text(json.dumps({'version': 2, 'maps': [{'id': 'a1b2c3d4e5f60718', 'game': 'store:steam:100000@c:\\steam\\steamapps\\common\\game0', 'name': 'My cave', 'ground': None}], 'bound': []}))
