use bevy::prelude::*;

mod ui;
mod game;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            game::plugin,
            ui::plugin
        ));
    }
}







