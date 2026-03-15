use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
pub enum GameState {
    #[default]
    MainMenu,
    InGame,
    Paused,
}

#[derive(Resource, Default)]
pub struct SessionConfig {
    pub name: String,
    pub host: bool,
    pub addr: String,
    pub selected_weapon: usize,
    pub map_path: String,
}

pub struct AppStatePlugin;
impl Plugin for AppStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>().init_resource::<SessionConfig>();
    }
}
