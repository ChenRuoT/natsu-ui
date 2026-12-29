#!/bin/sh
# Put the settings probe into a disposable Natsu checkout.
# usage: settings-probe.sh <checkout>
set -e
here=$(cd "$(dirname "$0")" && pwd)
src=$1/crates/natsu-gpui/src
cp "$here/settings-probe.rs" "$src/settings_probe.rs"
grep -q settings_probe "$src/main.rs" || sed -i \
    -e '0,/^mod accounts;/s//mod settings_probe;\nmod accounts;/' \
    -e '0,/^    let cli_args: Vec<_> = .*$/s//&\n    if settings_probe::run(\&cli_args) {\n        return;\n    }/' \
    "$src/main.rs"
grep -q 'fn scroll_page' "$src/settings/mod.rs" || cat >> "$src/settings/mod.rs" <<'RUST'

impl SettingsView {
    /// For the probe: scroll to a whole page. True on the last one.
    pub(crate) fn scroll_page(&self, page: usize) -> bool {
        let (view, most) = (self.scroll.bounds().size.height, self.scroll.max_offset().y);
        let y = ((view - px(60.)) * page as f32).min(most);
        self.scroll.set_offset(gpui::point(px(0.), -y));
        y >= most
    }
}
RUST
grep -q unfold_connections "$src/settings/pages/connections.rs" || cat >> "$src/settings/pages/connections.rs" <<'RUST'

impl SettingsView {
    /// For the probe: every folded part of this page open.
    pub(crate) fn unfold_connections(&mut self) {
        let state = &mut self.connections;
        (state.adding, state.advanced, state.url) = (true, true, true);
    }
}
RUST
grep -q unfold_mobile "$src/settings/pages/mobile.rs" || cat >> "$src/settings/pages/mobile.rs" <<'RUST'

impl SettingsView {
    /// For the probe: every folded part of this page open.
    pub(crate) fn unfold_mobile(&mut self) {
        self.mobile.away = true;
    }
}
RUST
