use bevy::{input::touch::TouchPhase, prelude::*, window::PrimaryWindow};

use crate::{click::ClickEvent, player::PlayerCommand};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update);
    }
}

fn update(
    camera_query: Single<(&Camera, &GlobalTransform)>,
    window: Single<&Window, With<PrimaryWindow>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut ev_click: MessageWriter<ClickEvent>,
    mut ev_player: MessageWriter<PlayerCommand>,
    mut touch_evr: MessageReader<TouchInput>,
) {
    let (camera, camera_global_transform) = *camera_query;

    let mut position = None;

    // read touches
    for ev in touch_evr.read() {
        if ev.phase == TouchPhase::Started {
            position = Some(ev.position);
        }
    }

    // read mouse clicks
    if buttons.just_pressed(MouseButton::Left) {
        if let Some(pos) = window.cursor_position() {
            position = Some(pos)
        }
    }

    // process the latest touch or mouse click
    if let Some(pos) = position {
        if let Ok(ray) = camera.viewport_to_world(camera_global_transform, pos) {
            if let Some(distance) = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y)) {
                let point = ray.get_point(distance);
                ev_click.write(ClickEvent(point));
                ev_player.write(PlayerCommand::Move(point));
            }
        }
    }
}
