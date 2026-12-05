use crate::components::navigation::Navigation;
use crate::data::PostMeta;
use bevy_ecs::prelude::{Entity, In, Query};
use cinnog::{Html, run_system_with_input, use_page};
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn BlogPost() -> impl IntoView {
    let (title, html) = run_system_with_input(get_post, use_page());

    view! {
        <Title text=title.clone() />
        <Navigation />
        <h1>{title}</h1>
        <div inner_html=html></div>
    }
}

fn get_post(In(page): In<Entity>, posts: Query<(&PostMeta, &Html)>) -> (String, String) {
    let (meta, html) = posts
        .get(page)
        .expect("posts are routed with their metadata");
    (meta.title.clone(), html.0.clone())
}
