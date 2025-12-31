//! 地球模块，地球模型显示交互等
use bevy::prelude::*;

pub struct EarthPlugin;

impl Plugin for EarthPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_earth);
    }
}

#[derive(Component)]
pub struct Earth;

fn setup_earth(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 地球半径 (缩放比例，假设 1 unit = 1000 km)
    // 真实地球半径 ~6371 km -> 6.371 units
    let earth_radius = 6.371;

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(earth_radius).mesh().uv(32, 18))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.1, 0.2, 0.8), // 简单的蓝色地球
            perceptual_roughness: 0.8,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Earth,
    ));
}