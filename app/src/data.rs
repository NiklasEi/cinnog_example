use bevy_ecs::component::Component;
use serde::Deserialize;

#[derive(Component, Clone, Default)]
pub struct Post;

#[derive(Component, Clone, Default)]
pub struct Person;

#[derive(Component, Deserialize, Clone)]
pub struct PostMeta {
    pub title: String,
    #[serde(default)]
    pub draft: bool,
}

#[derive(Component, Deserialize, Clone)]
pub struct Profile {
    pub name: String,
    pub age: u8,
}
