//! Generated widget registry is written here by `reaper_fxgen --widgets`.

use crate::modes::plugin_widget_bank::PluginWidgetBank;

pub fn page_count(_fx_name: &str) -> Option<usize> {
    None
}

pub fn create_page(_fx_name: &str, _page: usize) -> Option<Box<dyn PluginWidgetBank>> {
    None
}
