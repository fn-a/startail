use bevy::prelude::*;
use bevy::input::mouse::{MouseMotion, MouseWheel};

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera)
           .add_systems(Update, update_camera);
    }
}

#[derive(Component)]
pub struct OrbitCamera {
    pub focus: Vec3,
    pub radius: f32,
    pub orbit_sensitivity: f32,
    pub zoom_sensitivity: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            focus: Vec3::ZERO,
            radius: 15.0, // 初始距离
            orbit_sensitivity: 0.5,
            zoom_sensitivity: 1.0,
        }
    }
}

fn setup_camera(mut commands: Commands) {
    let translation = Vec3::new(0.0, 0.0, 15.0);
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(translation).looking_at(Vec3::ZERO, Vec3::Y),
        OrbitCamera::default(),
    ));
}

fn update_camera(
    mut ev_motion: MessageReader<MouseMotion>,
    mut ev_scroll: MessageReader<MouseWheel>,
    input_mouse: Res<ButtonInput<MouseButton>>,
    mut query: Query<(&mut Transform, &mut OrbitCamera)>,
    time: Res<Time>,
) {
    if let Ok((mut transform, mut camera)) = query.single_mut() {
        let mut rotation_move = Vec2::ZERO;
        let mut scroll = 0.0;
    
        if input_mouse.pressed(MouseButton::Left) {
            for ev in ev_motion.read() {
                rotation_move += ev.delta;
            }
        }
    
        for ev in ev_scroll.read() {
            scroll += ev.y;
        }
    
        if rotation_move.length_squared() > 0.0 {
            let delta_x = rotation_move.x * camera.orbit_sensitivity * time.delta_secs();
            let delta_y = rotation_move.y * camera.orbit_sensitivity * time.delta_secs();
    
            let yaw = Quat::from_rotation_y(-delta_x);
            let pitch = Quat::from_rotation_x(-delta_y);
    
            // 应用旋转
            transform.rotation = yaw * transform.rotation; // 绕全局 Y 轴旋转
            transform.rotation = transform.rotation * pitch; // 绕本地 X 轴旋转
        }
    
        if scroll.abs() > 0.0 {
            camera.radius -= scroll * camera.zoom_sensitivity;
            camera.radius = camera.radius.clamp(2.0, 100.0);
        }
    
        // 根据半径和当前旋转角度更新位置
        let forward = transform.forward();
        transform.translation = camera.focus - forward * camera.radius;
    }
}