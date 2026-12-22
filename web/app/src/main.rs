//! TMovie for the web (an iOS home-screen app): the Android phone app's screens, 1:1, in Leptos.

mod account;
mod api;
mod gate;
mod glue;
mod store;
mod ui;

use leptos::prelude::*;

fn main() {
    console_error_panic_hook_lite();
    if let Some(sw) = web_sys::window().map(|w| w.navigator().service_worker()) {
        let _ = sw.register("/sw.js");
    }
    // tm.clean(playlist): the core's ad filter, for hls.js's playlist loader in index.html.
    let clean = wasm_bindgen::closure::Closure::<dyn Fn(String) -> Option<String>>::new(tmovie_core::hls::clean_playlist);
    if let Some(tm) = web_sys::window().and_then(|w| js_sys::Reflect::get(&w, &"tm".into()).ok()) {
        let _ = js_sys::Reflect::set(&tm, &"clean".into(), clean.as_ref());
    }
    clean.forget();
    mount_to_body(ui::App);
}

/// Panics go to the console instead of failing silently.
fn console_error_panic_hook_lite() {
    std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
}
