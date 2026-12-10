use bevy::prelude::*;

pub struct PlayerPlugin;

const PLAYER_SPEED: f32 = 10.0;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, update)
            .add_message::<PlayerCommand>();
    }
}

#[derive(Component, Default)]
struct Player {
    state: PlayerState,
}

#[derive(Message)]
pub enum PlayerCommand {
    Move(Vec3),
}

#[derive(Default)]
enum PlayerState {
    #[default]
    Idle,
    Moving(Vec3),
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let debug_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.0, 0.0, 1.0),
        ..Default::default()
    });

    commands.spawn((
        Player::default(),
        Mesh3d(meshes.add(Sphere::new(1.0))),
        MeshMaterial3d(debug_material),
        Transform::from_xyz(0.0, 1.0, 0.0),
    ));
}

fn update(
    query: Single<(&mut Transform, &mut Player)>,
    time: Res<Time>,
    mut ev_player: MessageReader<PlayerCommand>,
) {
    let (mut player_transform, mut player) = query.into_inner();

    for ev in ev_player.read() {
        match ev {
            PlayerCommand::Move(location) => player.state = PlayerState::Moving(*location),
        }
    }

    match player.state {
        PlayerState::Idle => {}
        PlayerState::Moving(location) => {
            // Only move player by x and z
            let mut target = location;
            target.y = player_transform.translation.y;

            let delta = target - player_transform.translation;

            if delta.length() == 0.0 {
                player.state = PlayerState::Idle;
            } else {
                player_transform.translation +=
                    delta.clamp_length(0.0, time.delta_secs() * PLAYER_SPEED);
            }
        }
    }
}
