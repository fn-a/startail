use bevy::prelude::*;
use crate::satellite::Satellite;

pub struct UinteractPlugin;

impl Plugin for UinteractPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_uinteract)
           .add_systems(Update, update_uinteract);
    }
}

// 用于显示卫星数量的UI组件
#[derive(Component)]
pub struct SatelliteCounter;

// 用于显示当前时间的UI组件
#[derive(Component)]
pub struct DateTimeDisplay;

fn setup_uinteract(
    mut commands: Commands,
) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Start,
                justify_content: JustifyContent::Start,
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|parent| {
            // 显示卫星数量
            parent.spawn((
                Text::new("Satellites: Loading..."),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                SatelliteCounter,
            ));
        });
}

fn update_uinteract(
    satellite: Query<&Satellite>,
    mut text: Query<&mut Text, With<SatelliteCounter>>,
) {
    let count = satellite.iter().count();
    
    if let Ok(mut text) = text.single_mut() {
        text.0 = format!("Satellites: {}", count);
    }
}