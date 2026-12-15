use bevy::prelude::*;
use Oscilloscope::GamePlugin;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, GamePlugin))
        .run();
}