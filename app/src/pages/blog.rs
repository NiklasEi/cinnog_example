use crate::components::navigation::Navigation;
use crate::data::{Post, PostMeta};
use bevy_ecs::prelude::{Query, With};
use cinnog::{OutputPath, run_system};
use leptos::prelude::*;

#[component]
pub fn Blog() -> impl IntoView {
    let posts = run_system(get_posts);

    view! {
        <Navigation />
        <h1>"Blog posts:"</h1>

        <ul class="people-links">
            {posts
                .into_iter()
                .map(|(title, path)| {
                    view! {
                        <li>
                            <a href=path>{title}</a>
                        </li>
                    }
                })
                .collect::<Vec<_>>()}
        </ul>
    }
}

fn get_posts(posts: Query<(&PostMeta, &OutputPath), With<Post>>) -> Vec<(String, String)> {
    posts
        .iter()
        .filter(|(meta, _)| !meta.draft)
        .map(|(meta, path)| (meta.title.clone(), path.to_string()))
        .collect()
}
