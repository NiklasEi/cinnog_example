use crate::SiteName;
use crate::data::Profile;
use bevy_ecs::system::Query;
use cinnog::{OutputPath, expect_resource, run_system};
use leptos::prelude::*;

#[component]
pub fn Navigation() -> impl IntoView {
    let site_name = expect_resource::<SiteName>().0;
    let persons = run_system(get_people);
    view! {
        <div class="nav">
            <a href="/">{site_name}</a>
            <ul class="people-links">
                <li>
                    <a href="/blog/">Blog</a>
                </li>
                {persons
                    .into_iter()
                    .map(|(path, name)| {
                        view! {
                            <li>
                                <a href=path>{name}</a>
                            </li>
                        }
                    })
                    .collect::<Vec<_>>()}
            </ul>
        </div>
    }
}

fn get_people(people: Query<(&OutputPath, &Profile)>) -> Vec<(String, String)> {
    people
        .iter()
        .map(|(path, profile)| (path.to_string(), profile.name.clone()))
        .collect()
}
