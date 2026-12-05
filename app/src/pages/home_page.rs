use crate::components::counter::Counter;
use crate::components::navigation::Navigation;
use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <Navigation />
        <h1>"Welcome to Leptos!"</h1>
        <Counter />
    }
}
