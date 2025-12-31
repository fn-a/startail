use bevy::prelude::*;

mod camera;
mod earth;
mod moon;
mod system;
mod dataset;
mod satellite;
mod uinteract;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::BLACK))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "StarTail - 3D Satellite Tracking".into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_plugins(camera::CameraPlugin)
        .add_plugins(earth::EarthPlugin)
        .add_plugins(satellite::SatellitePlugin)
        .add_plugins(uinteract::UinteractPlugin)
        .run();
}

fn setup(mut commands: Commands) {
    // 添加环境光
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 0.2,
        ..default()
    });

    // 添加主光源 (模拟太阳)
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 10.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y)
    ));
}
