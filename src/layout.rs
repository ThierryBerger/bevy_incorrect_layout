use bevy::prelude::*;
pub fn plugin(app: &mut App) {
    app.add_systems(Startup, (spawn_camera, spawn_reward_screen).chain());
}

#[derive(Component)]
pub struct RewardUI;

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, IsDefaultUiCamera));
}

pub fn spawn_reward_screen(mut commands: Commands) {
    commands
        .spawn((
            RewardUI,
            Node {
                flex_direction: FlexDirection::Column,
                ..default()
            },
        ))
        .with_children(|commands| {
            commands
                .spawn((
                    BackgroundColor(Color::srgba(0.6, 0.4, 0.4, 0.7)),
                    Node {
                        width: Val::Px(300.0),
                        ..default()
                    },
                ))
                .with_children(|commands| {
                    commands.spawn((Text::new(
                        "Impressive minimal '\u{2068}reproduction\u{2069}'!",
                    ),));
                });
            commands
                .spawn((
                    BackgroundColor(Color::srgba(0.4, 0.6, 0.4, 0.7)),
                    Node {
                        width: Val::Px(300.0),
                        ..default()
                    },
                ))
                .with_children(|commands| {
                    commands.spawn((Text::new("Impressive minimal 'reproduction'!"),));
                });
        });
}
