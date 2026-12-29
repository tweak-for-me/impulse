"""The app's own files for a scenario: prep.py <plain|pane>. `pane`: the overlay goes over the game, the minimap shows there."""
import json, os, pathlib, sys

data = next(pathlib.Path(os.environ['WINEPREFIX'], 'drive_c/users').glob('*/AppData/Local')) / 'Impulse'
settings = {'version': 2, 'disclaimer_seen': True, 'accounts_agreed': [], 'no_update_check': True, 'language': 'en', 'map_tour_seen': True}
if os.environ.get('AUDIT_REMOTE'):
    settings |= {'remote': True, 'risk_agreed': True, 'remote_address': os.environ['AUDIT_REMOTE']}
docks = []
if sys.argv[1] == 'pane':
    settings |= {'overlay_in_game': False, 'skip_exclusive_warning': True}
    docks = [{'id': 'minimap', 'shown': True}]
(data / 'settings.json').write_text(json.dumps(settings))
(data / 'docks.json').write_text(json.dumps(docks))
# The second engine's trainer picked for the open game (`IMPULSE_AUDIT_ENGINES=2`).
picked = {'choices': {'second': 'audit:' + os.environ.get('IMPULSE_AUDIT_CATALOG', '6649')}}
games = {'store:steam:100000@c:\\steam\\steamapps\\common\\game0': picked} if os.environ.get('IMPULSE_AUDIT_ENGINES') == '2' else {}
(data / 'selection.json').write_text(json.dumps({'version': 2, 'games': games}))
# A zoom or a view kept from another run would change how much moves.
for name in ('games.json', 'window.json', 'minimap.json', 'map.json', 'player.json'):
    (data / name).unlink(missing_ok=True)
