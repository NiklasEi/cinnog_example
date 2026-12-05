use crate::components::counter::Counter;
use crate::components::navigation::Navigation;
use crate::data::Profile;
use leptos::prelude::*;

#[component]
pub fn PersonPage(profile: Profile) -> impl IntoView {
    view! {
        <Navigation />
        <h1>"Hello " {profile.name} ", welcome to Leptos!"</h1>
        <Counter />
    }
}
