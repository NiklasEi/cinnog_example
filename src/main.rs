use bevy_app::{App, AppExit};
use bevy_ecs::prelude::*;
use cinnog::prelude::*;
use cinnog_example::data::{Person, Post, PostMeta, Profile};
use cinnog_example::pages::blog::{Blog, PostLink};
use cinnog_example::pages::blog_post::BlogPost;
use cinnog_example::pages::home_page::HomePage;
use cinnog_example::pages::not_found::NotFound;
use cinnog_example::pages::person::PersonPage;
use cinnog_example::{SiteName, shell};
use leptos::view;

fn main() -> AppExit {
    let mut app = App::new();
    app.insert_resource(SiteName("Bevy ECS + Leptos = 💕".to_owned()))
        .add_plugins((
            CinnogPlugin,
            LeptosPlugin::new(shell),
            FileSource::new("blog/**/*.md", Post),
            FileSource::new("people/*.ron", Person),
            MarkdownPlugin,
            RonPlugin,
            Extract::<PostMeta, With<Post>>::default(),
            Extract::<Profile, With<Person>>::default(),
        ))
        .add_systems(
            Route,
            (
                route_pages,
                route_blog_index.after(route_pages),
                route_humans_txt,
            ),
        )
        .add_systems(Render, render_humans_txt);
    if cfg!(feature = "development") {
        app.add_plugins(ServePlugin);
    }
    app.run()
}

fn route_pages(
    posts: Query<(Entity, &SourceFile), With<PostMeta>>,
    people: Query<(Entity, &SourceFile), With<Profile>>,
    mut commands: Commands,
) {
    commands.spawn((OutputPath::new("/"), LeptosPage::new(HomePage)));
    commands.spawn((OutputPath::new("/404.html"), LeptosPage::new(NotFound)));
    for (post, file) in &posts {
        commands.entity(post).insert((
            OutputPath::new(format!("/blog/{}/", file.stem())),
            LeptosPage::new(|meta: PostMeta, html: Html| view! { <BlogPost meta html /> }),
        ));
    }
    for (person, file) in &people {
        commands.entity(person).insert((
            OutputPath::new(format!("/person/{}/", file.stem())),
            LeptosPage::new(|profile: Profile| view! { <PersonPage profile /> }),
        ));
    }
}

fn route_blog_index(posts: Query<(&PostMeta, &OutputPath)>, mut commands: Commands) {
    let mut posts: Vec<PostLink> = posts
        .iter()
        .filter(|(meta, _)| !meta.draft)
        .map(|(meta, path)| PostLink {
            title: meta.title.clone(),
            date: meta.date,
            path: path.to_string(),
        })
        .collect();
    posts.sort_by_key(|post| std::cmp::Reverse(post.date));
    commands.spawn((
        OutputPath::new("/blog/"),
        LeptosPage::new(move || view! { <Blog posts=posts.clone() /> }),
    ));
}

#[derive(Component)]
struct HumansTxt;

fn route_humans_txt(mut commands: Commands) {
    commands.spawn((OutputPath::new("/humans.txt"), HumansTxt));
}

fn render_humans_txt(
    humans_txt: Single<Entity, With<HumansTxt>>,
    people: Query<&Profile>,
    mut commands: Commands,
) {
    let mut people: Vec<_> = people.iter().collect();
    people.sort_by_key(|person| &person.name);
    let team: String = people
        .iter()
        .map(|person| format!("    {} ({})\n", person.name, person.age))
        .collect();
    commands
        .entity(*humans_txt)
        .insert(Contents::from(format!("/* TEAM */\n{team}")));
}
