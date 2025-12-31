//! 卫星模块，卫星模型轨道显示运行等
use bevy::prelude::*;
use chrono::{DateTime, Utc};
use sgp4::{Constants, Elements, MinutesSinceEpoch};
use crate::dataset;

pub struct SatellitePlugin;

impl Plugin for SatellitePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_satellite)
           .add_systems(Update, update_satellite);
    }
}

#[derive(Component)]
pub struct Satellite {
    pub name: String,
    pub constants: Constants,
    pub epoch: DateTime<Utc>,
}

fn setup_satellite(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let tles = dataset::load_samples();
    
    let mesh_handle = meshes.add(Sphere::new(0.1).mesh().uv(16, 8));
    let material_handle = materials.add(StandardMaterial {
        base_color: Color::srgb(0.8, 0.2, 0.1),
        emissive: LinearRgba::new(1.0, 0.0, 0.0, 1.0),
        ..default()
    });

    for tle in tles {
        // 解析 TLE
        let elements = match Elements::from_tle(
            Some(tle.name.clone()),
            tle.line1.as_bytes(),
            tle.line2.as_bytes(),
        ) {
            Ok(e) => e,
            Err(e) => {
                eprintln!("Failed to parse TLE for {}: {}", tle.name, e);
                continue;
            }
        };

        let constants = match Constants::from_elements(&elements) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to create constants for {}: {}", tle.name, e);
                continue;
            }
        };

        // SGP4 元素结构体通常会将“纪元”属性以日期时间的形式进行展示
        // 将其存储起来以便计算时间差值
        let epoch = elements.datetime;

        commands.spawn((
            Mesh3d(mesh_handle.clone()),
            MeshMaterial3d(material_handle.clone()),
            Transform::from_xyz(0.0, 0.0, 0.0),
            Satellite {
                name: tle.name,
                constants,
                epoch: DateTime::from_naive_utc_and_offset(epoch, Utc),
            },
        ));
    }
}

fn update_satellite(
    mut query: Query<(&mut Transform, &Satellite)>,
) {
    let now = Utc::now();

    for (mut transform, satellite) in query.iter_mut() {
        // 计算自 TLE epoch 以来的分钟数
        let minutes_since_epoch = (now - satellite.epoch).num_seconds() as f64 / 60.0;

        // SGP4 传播
        if let Ok(prediction) = satellite.constants.propagate(MinutesSinceEpoch(minutes_since_epoch)) {
            // SGP4 输出单位是 km
            // 我们的场景单位是 1 unit = 1000 km
            // 坐标系转换:
            // SGP4 (TEME): X=Vernal Equinox, Z=North Pole
            // Bevy: Y=Up
            // Mapping: SGP4 X -> Bevy X, SGP4 Z -> Bevy Y, SGP4 Y -> Bevy Z
            
            let x = prediction.position[0] / 1000.0;
            let y = prediction.position[1] / 1000.0;
            let z = prediction.position[2] / 1000.0;

            // 简单的坐标映射，暂不考虑精确的坐标系旋转
            transform.translation = Vec3::new(x as f32, z as f32, y as f32);
        }
    }
}