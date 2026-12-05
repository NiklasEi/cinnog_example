mod components;
pub mod data;
pub mod pages;

use bevy_ecs::prelude::Resource;
use leptos::prelude::*;
use leptos_meta::*;

pub fn shell(options: LeptosOptions, page: AnyView) -> impl IntoView {
    provide_meta_context();
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options islands=true />
                <MetaTags />
            </head>
            <body>
                <Stylesheet href="/pkg/cinnog_example.css" />
                <Title text="Welcome to Leptos" />
                <main>{page}</main>
            </body>
        </html>
    }
}

#[derive(Resource, Clone)]
pub struct SiteName(pub String);

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_islands();
}
