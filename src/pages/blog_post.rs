use crate::components::navigation::Navigation;
use crate::data::PostMeta;
use cinnog::Html;
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn BlogPost(meta: PostMeta, html: Html) -> impl IntoView {
    view! {
        <Title text=meta.title.clone() />
        <Navigation />
        <h1>{meta.title}</h1>
        <time datetime=meta.date.to_string()>
            {meta.date.format("%B %-d, %Y").to_string()}
        </time>
        <div inner_html=html.0></div>
    }
}
