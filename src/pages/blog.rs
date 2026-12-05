use crate::components::navigation::Navigation;
use chrono::NaiveDate;
use leptos::prelude::*;

#[derive(Clone)]
pub struct PostLink {
    pub title: String,
    pub date: NaiveDate,
    pub path: String,
}

#[component]
pub fn Blog(posts: Vec<PostLink>) -> impl IntoView {
    view! {
        <Navigation />
        <h1>"Blog posts:"</h1>

        <ul class="people-links">
            {posts
                .into_iter()
                .map(|post| {
                    view! {
                        <li>
                            <a href=post.path>{post.title}</a>
                            " "
                            <time datetime=post.date.to_string()>
                                {post.date.format("%B %-d, %Y").to_string()}
                            </time>
                        </li>
                    }
                })
                .collect::<Vec<_>>()}
        </ul>
    }
}
