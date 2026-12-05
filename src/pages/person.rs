use crate::components::counter::Counter;
use crate::components::navigation::Navigation;
use crate::data::Profile;
use bevy_ecs::prelude::{Entity, In, Query};
use cinnog::{run_system_with_input, use_page};
use leptos::prelude::*;

#[component]
pub fn PersonPage() -> impl IntoView {
    let name = run_system_with_input(get_name, use_page());

    view! {
        <Navigation />
        <h1>"Hello " {name} ", welcome to Leptos!"</h1>
        <Counter />
    }
}

fn get_name(In(page): In<Entity>, people: Query<&Profile>) -> String {
    people
        .get(page)
        .expect("people are routed with their profile")
        .name
        .clone()
}
