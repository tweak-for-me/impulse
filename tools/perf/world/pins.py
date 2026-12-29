# pins.py <checkout of impulse>: what a tick of the pins costs on the UI thread, by part, into the log. For a copy that is never pushed.
import pathlib, sys
p = pathlib.Path(sys.argv[1]) / 'crates/shell/src/overlay/world/mod.rs'; t = p.read_text()
def one(old, new):
    global t
    assert t.count(old) == 1, (old, t.count(old))
    t = t.replace(old, new)
one('        let pins = live.standing(player, settings, &mut painter.images, painter.scale, draft, cx);\n',
    '        let began = std::time::Instant::now();\n        let pins = live.standing(player, settings, &mut painter.images, painter.scale, draft, cx);\n        let stood = began.elapsed();\n')
one('        let marks = painter.marks(&pins, fit.as_ref(), focus, hints, cx);\n',
    '        let marking = std::time::Instant::now();\n        let marks = painter.marks(&pins, fit.as_ref(), focus, hints, cx);\n        let marked = marking.elapsed();\n        let giving = std::time::Instant::now();\n        let mut gave = 0;\n')
one('            scene.atlas(painter.atlas.size, bgra);\n        }\n        scene.show(marks);\n        self.draw_aim(cx);\n',
    '            gave = bgra.len();\n            scene.atlas(painter.atlas.size, bgra);\n        }\n        let given = giving.elapsed();\n        let count = marks.len();\n        scene.show(marks);\n        self.draw_aim(cx);\n        log::info!("audit pins: {} pins {count} marks, standing {stood:?}, marks {marked:?}, atlas {given:?} of {gave} bytes, all {:?}", pins.len(), began.elapsed());\n')
p.write_text(t)
