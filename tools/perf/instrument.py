"""Wires the audit's counters into three worktrees: instrument.py <impulse> <tweak-ui> <impulse-overlay>. Never on perf/audit."""
import pathlib, shutil, subprocess, sys

here = pathlib.Path(__file__).parent
impulse, kit, overlay = map(pathlib.Path, sys.argv[1:4])

def sub(path, pairs):
    text = path.read_text()
    for old, new in pairs:
        assert text.count(old) == 1, (path, text.count(old), old[:80])
        text = text.replace(old, new)
    path.write_text(text)

gpui = kit / 'vendor/gpui/crates/gpui/src'
shutil.copy(here / 'gpui_audit.rs', gpui / 'audit.rs')
sub(gpui / 'gpui.rs', [('mod asset_cache;\n', 'mod asset_cache;\npub mod audit;\n')])
relaxed = 'std::sync::atomic::Ordering::Relaxed'
scope = '        let _scope = crate::audit::Scope::enter(type_name::<V>(), self.entity_id.map(|id| id.as_u64()), "%s");\n'
steps = {
    'request_layout': '    ) -> (LayoutId, Self::RequestLayoutState) {\n',
    'prepaint': '    ) -> Option<AnyElement> {\n',
    'paint': '        _request_layout: &mut Self::RequestLayoutState,\n        element: &mut Self::PrepaintState,\n        window: &mut Window,\n        cx: &mut App,\n    ) {\n',
}
stateful = '        if let Some(entity_id) = self.entity_id {\n            // Stateful path'
sub(gpui / 'view.rs', [
    ("""        self.update(cx, |this, cx| {
            Render::render(this, window, cx).into_any_element()
        })""", """        crate::audit::view(type_name::<T>());
        self.update(cx, |this, cx| {
            Render::render(this, window, cx).into_any_element()
        })"""),
    *((end + stateful, end + scope % name + stateful) for name, end in steps.items()),
])
notify = '    #[track_caller]\n    pub fn notify('
sub(gpui / 'app.rs', [
    ('    pub fn notify(&mut self, entity_id: EntityId) {\n', notify + '&mut self, entity_id: EntityId) {\n        crate::audit::notified(entity_id.as_u64(), std::panic::Location::caller());\n'),
])
sub(gpui / 'app/context.rs', [('    pub fn notify(&mut self) {\n', notify + '&mut self) {\n')])
sub(gpui / 'app/entity_map.rs', [
    ('        let handle = slot.0;\n', '        let handle = slot.0;\n        crate::audit::named::<T>(handle.entity_id.as_u64());\n'),
])
sub(gpui / 'window.rs', [
    ('            move |request_frame_options| {\n', f'            move |request_frame_options| {{\n                crate::audit::REQUESTS.fetch_add(1, {relaxed});\n'),
    ('    pub fn draw(&mut self, cx: &mut App) -> ArenaClearNeeded {\n', '    pub fn draw(&mut self, cx: &mut App) -> ArenaClearNeeded {\n        let _draw = crate::audit::Draw::begin();\n'),
    ('        let mut views = self.invalidator.take_views();\n', '        let mut views = self.invalidator.take_views();\n        crate::audit::dirtied(&views, self.refreshing);\n'),
    ('        self.platform_window.draw(&self.rendered_frame.scene);\n', f'        crate::audit::PRESENTS.fetch_add(1, {relaxed});\n        self.platform_window.draw(&self.rendered_frame.scene);\n'),
])
app = impulse / 'crates/app'
shutil.copy(here / 'audit_source.rs', app / 'src/audit.rs')
sub(app / 'src/main.rs', [
    ('mod host;\n', 'mod audit;\nmod host;\n'),
    ('fn main() {\n', '#[global_allocator]\nstatic COUNTED: audit::Counted = audit::Counted;\n\nfn main() {\n    audit::count();\n'),
    ('vec![wand(&data_dir), tables(&paths)]', 'if audit::on() { audit::slots() } else { vec![wand(&data_dir), tables(&paths)] }'),
])
sub(app / 'Cargo.toml', [('gpui-kit.workspace = true\n', 'blocking.workspace = true\nfutures.workspace = true\ngpui-kit.workspace = true\n')])

# What a blur or a pour asks of the GPU: textures made, pixels its pass shades.
renderer = kit / 'vendor/gpui/crates/gpui_renderer_d3d11/src/directx_renderer'
sub(renderer / 'backdrop.rs', [('        let (mut texture, mut target, mut view) = (None, None, None);\n', f'        gpui::audit::TEXTURES.fetch_add(size.width as u64 * size.height as u64 * 4, {relaxed});\n        let (mut texture, mut target, mut view) = (None, None, None);\n')])
sub(renderer / 'morph.rs', [('        let Some(shape) = morph.shape else { return Ok(()) };\n', f'        let Some(shape) = morph.shape else {{ return Ok(()) }};\n        gpui::audit::POURED.fetch_add(reach.size.width as u64 * reach.size.height as u64, {relaxed});\n')])

# The link a phone pairs with, printed: a browser under test opens it.
sub(impulse / 'crates/shell/src/remote/server.rs', [(
    '        on.qr = QrCode::encode_text(&on.invite, QrCodeEcc::Medium).ok().map(Arc::new);\n',
    '        on.qr = QrCode::encode_text(&on.invite, QrCodeEcc::Medium).ok().map(Arc::new);\n        if std::env::var_os("IMPULSE_AUDIT").is_some() {\n            eprintln!("audit: invite {}", on.invite);\n        }\n',
)])
# Plays Windows for the parts that behave otherwise under Wine: a game may run unhosted, the overlay goes over it.
sub(impulse / 'crates/agent/src/lib.rs', [
    ('pub fn wine() -> bool {\n', 'pub fn wine() -> bool {\n    if std::env::var_os("IMPULSE_AUDIT_WINDOWS").is_some() {\n        return false;\n    }\n'),
])
# `IMPULSE_AUDIT_NO_LIMIT`: a frame within the rate limit asks again on every vblank, as before `limit_frames`.
window = kit / 'vendor/gpui/crates/gpui_platform_windows/src/window.rs'
if 'fn limit_frames' in window.read_text():
    sub(window, [('        self.state.frame_demand.limit(until);\n', '        if std::env::var_os("IMPULSE_AUDIT_NO_LIMIT").is_none() {\n            self.state.frame_demand.limit(until);\n        }\n')])
# `IMPULSE_AUDIT_HZ`: a display of that rate in place of the compositor's clock, which is 60 Hz under Wine.
sub(kit / 'vendor/gpui/crates/gpui_platform_windows/src/vsync.rs', [
    ('        let f = Box::new(|| unsafe { DwmFlush().is_ok() });\n', """        let hz = std::env::var("IMPULSE_AUDIT_HZ").ok().and_then(|hz| hz.parse::<f64>().ok());
        let (started, period) = (Instant::now(), 1. / hz.unwrap_or(60.));
        let f: Box<dyn Fn() -> bool> = match hz {
            Some(_) => Box::new(move || {
                let now = started.elapsed().as_secs_f64();
                let mut next = ((now / period).floor() + 1.) * period;
                if next - now < 0.0012 {
                    next += period;
                }
                std::thread::sleep(Duration::from_secs_f64(next - now));
                true
            }),
            None => Box::new(|| unsafe { DwmFlush().is_ok() }),
        };
"""),
])
# What is drawn and what is presented are two things: an off-screen window's frames go to the overlay alone.
sub(renderer.with_suffix('.rs'), [('    fn present(&mut self) -> Result<()> {\n', '    fn present(&mut self) -> Result<()> {\n        gpui::audit::view("swap.present");\n')])
sub(impulse / 'crates/overlay/src/lib.rs', [('mod canvas;\n', 'pub use overlay_gpu::audit;\n\nmod canvas;\n')])
# The overlay's thread and the DLL in the game. The grey picture in it stands in for one a software GPU cannot share.
subprocess.run(['git', '-C', overlay, 'apply', here.resolve() / 'proton/overlay-counters.patch'], check=True)
