pub mod layout;

use bevy::prelude::*;

pub fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(layout::plugin)
        .run();
}
