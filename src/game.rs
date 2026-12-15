use bevy::prelude::*;

pub mod port;
pub mod display;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup);
    app.add_plugins(display::plugin);
    app.add_plugins(port::plugin);
}

fn setup(
    mut commands: Commands
) {
    commands.spawn_scene(
        bsn! {
            Camera2d
        }
    );
}
