use bevy::prelude::*;

const PLAYER_SPEED: f32 = 200.0;
const GRAVITY: f32 = -9.8 * 25.0; // Pixels per second squared (negative for downward pull, further reduced for slower fall)
const JUMP_VELOCITY: f32 = 400.0; // Positive for upward jump
const SHUTTLECOCK_INITIAL_SPEED: f32 = 500.0; // Increased speed
const SHUTTLECOCK_DRAG: f32 = 0.99; // Multiplier per frame
const NET_HEIGHT: f32 = 150.0;
const NET_WIDTH: f32 = 10.0;

#[derive(Component)]
struct Player {
    velocity: Vec2,
    is_jumping: bool,
    score: u32,
    player_id: u8, // 1 or 2
}

#[derive(Component)]
struct Shuttlecock {
    velocity: Vec2,
}

#[derive(Component)]
struct Net;

#[derive(Event)]
struct ScoreEvent {
    player_id: u8,
}

#[derive(Component)]
struct ScoreDisplay; // New component to identify the score display text

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(AssetPlugin {
            file_path: "resources".to_string(), // Set the asset folder to "resources"
            ..default()
        }))
        .insert_resource(ClearColor(Color::WHITE)) // Set window background to white
        .add_event::<ScoreEvent>() // Register the event
        .add_systems(Startup, setup)
        .add_systems(Update, (
            player_movement,
            shuttlecock_physics,
            shuttlecock_ground_net_collision, // Renamed and modified
            shuttlecock_player_collision,     // New system
            handle_scoring_events,            // New system
            update_score_display,
        ))
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        TextBundle::from_sections([
            TextSection::new(
                "Player 1: 0",
                TextStyle {
                    font_size: 40.0,
                    color: Color::BLACK, // Changed text color to black for white background
                    ..default()
                },
            ),
            TextSection::new(
                "   Player 2: 0",
                TextStyle {
                    font_size: 40.0,
                    color: Color::BLACK, // Changed text color to black for white background
                    ..default()
                },
            ),
        ])
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        }),
        ScoreDisplay, // Add ScoreDisplay component
    ));
    commands.spawn(Camera2dBundle::default());

    // Player 1
    commands.spawn((
        SpriteBundle {
            texture: asset_server.load("player.png"),
            transform: Transform::from_xyz(-300.0, -250.0, 0.0), // Adjust position for Bevy's coordinate system
            sprite: Sprite {
                custom_size: Some(Vec2::new(120.0, 240.0)), // Further doubled size
                ..default()
            },
            ..default()
        },
        Player {
            velocity: Vec2::new(0.0, 0.0),
            is_jumping: false,
            score: 0,
            player_id: 1,
        },
    ));

    // Player 2
    commands.spawn((
        SpriteBundle {
            texture: asset_server.load("player.png"),
            transform: Transform {
                translation: Vec3::new(300.0, -250.0, 0.0), // Adjust position for Bevy's coordinate system
                scale: Vec3::new(-1.0, 1.0, 1.0), // Flip horizontally for player 2
                ..default()
            },
            sprite: Sprite {
                custom_size: Some(Vec2::new(120.0, 240.0)), // Further doubled size
                ..default()
            },
            ..default()
        },
        Player {
            velocity: Vec2::new(0.0, 0.0),
            is_jumping: false,
            score: 0,
            player_id: 2,
        },
    ));

    // Shuttlecock
    commands.spawn((
        SpriteBundle {
            texture: asset_server.load("shuttlecock.png"),
            transform: Transform::from_xyz(-200.0, 100.0, 0.0), // Adjusted initial position for left player
            sprite: Sprite {
                custom_size: Some(Vec2::new(40.0, 40.0)), // Further doubled size
                ..default()
            },
            ..default()
        },
        Shuttlecock {
            velocity: Vec2::new(0.0, 0.0),
        },
    ));

    // Net
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.4, 0.4, 0.4),
                custom_size: Some(Vec2::new(NET_WIDTH, NET_HEIGHT)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, -300.0 + NET_HEIGHT / 2.0, 0.0), // Centered at x=0, bottom at y=-300
            ..default()
        },
        Net,
    ));
}

fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Player, &mut Transform)>,
    time: Res<Time>,
) {
    for (mut player, mut transform) in query.iter_mut() {
        let mut x_direction = 0.0;

        if player.player_id == 1 {
            if keyboard_input.pressed(KeyCode::KeyA) {
                x_direction -= 1.0;
            }
            if keyboard_input.pressed(KeyCode::KeyD) {
                x_direction += 1.0;
            }
            if keyboard_input.just_pressed(KeyCode::KeyW) && !player.is_jumping {
                player.velocity.y = JUMP_VELOCITY;
                player.is_jumping = true;
            }
        } else { // player_id == 2
            if keyboard_input.pressed(KeyCode::ArrowLeft) {
                x_direction -= 1.0;
            }
            if keyboard_input.pressed(KeyCode::ArrowRight) {
                x_direction += 1.0;
            }
            if keyboard_input.just_pressed(KeyCode::ArrowUp) && !player.is_jumping {
                player.velocity.y = JUMP_VELOCITY;
                player.is_jumping = true;
            }
        }

        transform.translation.x += x_direction * PLAYER_SPEED * time.delta_seconds();

        // Apply gravity
        player.velocity.y += GRAVITY * time.delta_seconds();
        transform.translation.y += player.velocity.y * time.delta_seconds();

        // Simple ground collision (assuming ground is at y = -250.0 for players)
        if transform.translation.y < -250.0 {
            transform.translation.y = -250.0;
            player.velocity.y = 0.0;
            player.is_jumping = false;
        }
    }
}

fn update_score_display(
    player_query: Query<&Player>,
    mut text_query: Query<&mut Text, With<ScoreDisplay>>, // Query for Text with ScoreDisplay
) {
    let mut player1_score = 0;
    let mut player2_score = 0;

    for player in player_query.iter() {
        if player.player_id == 1 {
            player1_score = player.score;
        } else {
            player2_score = player.score;
        }
    }

    let mut text = text_query.single_mut();
    text.sections[0].value = format!("Player 1: {}", player1_score);
    text.sections[1].value = format!("   Player 2: {}", player2_score);
}

fn shuttlecock_ground_net_collision(
    mut param_set: ParamSet<(
        Query<(&mut Shuttlecock, &mut Transform)>,
        Query<&Transform, With<Net>>,
    )>,
    mut score_events: EventWriter<ScoreEvent>,
) {
    // First, get the immutable net transform
    let net_query_ref = param_set.p1();
    let net_transform = net_query_ref.single().clone(); // Clone to release borrow on param_set

    // Then, get the mutable shuttlecock data
    let mut shuttlecock_query_ref = param_set.p0();
    let (mut shuttlecock, mut shuttlecock_transform) = shuttlecock_query_ref.single_mut();

    // Shuttlecock collision with ground
    if shuttlecock_transform.translation.y < -295.0 { // Assuming ground is at y = -300.0, shuttlecock size 10
        // Award point and reset shuttlecock
        let scoring_player_id = if shuttlecock_transform.translation.x < 0.0 { 2 } else { 1 };
        score_events.send(ScoreEvent { player_id: scoring_player_id });

        // Reset shuttlecock to above the player who did NOT score
        let reset_x = if scoring_player_id == 1 { -300.0 } else { 300.0 }; // If P1 scored, reset above P2; if P2 scored, reset above P1
        shuttlecock_transform.translation = Vec3::new(reset_x, 100.0, 0.0);
        shuttlecock.velocity = Vec2::new(0.0, 0.0);
    }

    // Shuttlecock collision with net
    let net_half_width = NET_WIDTH / 2.0;
    let net_half_height = NET_HEIGHT / 2.0;
    let net_min_x = net_transform.translation.x - net_half_width;
    let net_max_x = net_transform.translation.x + net_half_width;
    let net_min_y = net_transform.translation.y - net_half_height;
    let net_max_y = net_transform.translation.y + net_half_height;

    let shuttlecock_half_size = 5.0; // Half of custom_size 10.0
    let shuttlecock_min_x = shuttlecock_transform.translation.x - shuttlecock_half_size;
    let shuttlecock_max_x = shuttlecock_transform.translation.x + shuttlecock_half_size;
    let shuttlecock_min_y = shuttlecock_transform.translation.y - shuttlecock_half_size;
    let shuttlecock_max_y = shuttlecock_transform.translation.y + shuttlecock_half_size;

    let collision_with_net = shuttlecock_max_x > net_min_x
        && shuttlecock_min_x < net_max_x
        && shuttlecock_max_y > net_min_y
        && shuttlecock_min_y < net_max_y;

    if collision_with_net {
        shuttlecock.velocity.x *= -1.0; // Bounce off net horizontally
        // Adjust position to prevent sticking
        if shuttlecock_transform.translation.x < net_transform.translation.x {
            shuttlecock_transform.translation.x = net_min_x - shuttlecock_half_size;
        } else {
            shuttlecock_transform.translation.x = net_max_x + shuttlecock_half_size;
        }
    }
}

fn shuttlecock_player_collision(
    mut shuttlecock_query: Query<(&mut Shuttlecock, &Transform)>,
    player_query: Query<(&Player, &Transform)>,
) {
    let (mut shuttlecock, shuttlecock_transform) = shuttlecock_query.single_mut();

    // Shuttlecock collision with players
    for (player, player_transform) in player_query.iter() {
        let player_half_width = 15.0; // Half of custom_size 30.0
        let player_half_height = 30.0; // Half of custom_size 60.0
        let player_min_x = player_transform.translation.x - player_half_width;
        let player_max_x = player_transform.translation.x + player_half_width;
        let player_min_y = player_transform.translation.y - player_half_height;
        let player_max_y = player_transform.translation.y + player_half_height;

        let shuttlecock_half_size = 5.0; // Half of custom_size 10.0
        let shuttlecock_min_x = shuttlecock_transform.translation.x - shuttlecock_half_size;
        let shuttlecock_max_x = shuttlecock_transform.translation.x + shuttlecock_half_size;
        let shuttlecock_min_y = shuttlecock_transform.translation.y - shuttlecock_half_size;
        let shuttlecock_max_y = shuttlecock_transform.translation.y + shuttlecock_half_size;

        let collision_with_player = shuttlecock_max_x > player_min_x
            && shuttlecock_min_x < player_max_x
            && shuttlecock_max_y > player_min_y
            && shuttlecock_min_y < player_max_y;

        if collision_with_player {
            let direction = if player.player_id == 1 { 1.0 } else { -1.0 };
            shuttlecock.velocity = Vec2::new(direction * SHUTTLECOCK_INITIAL_SPEED, SHUTTLECOCK_INITIAL_SPEED); // Positive for upward hit
        }
    }
}

fn handle_scoring_events(
    mut score_events: EventReader<ScoreEvent>,
    mut player_query: Query<&mut Player>, // Removed unnecessary parentheses
) {
    for event in score_events.read() {
        for mut player in player_query.iter_mut() {
            if player.player_id == event.player_id {
                player.score += 1;
            }
        }
    }
}

fn shuttlecock_physics(mut shuttlecock_query: Query<(&mut Shuttlecock, &mut Transform)>, time: Res<Time>) {
    for (mut shuttlecock, mut transform) in shuttlecock_query.iter_mut() {
        // Apply gravity
        shuttlecock.velocity.y += GRAVITY * time.delta_seconds();
        transform.translation.y += shuttlecock.velocity.y * time.delta_seconds();
        transform.translation.x += shuttlecock.velocity.x * time.delta_seconds();

        // Apply drag
        shuttlecock.velocity *= SHUTTLECOCK_DRAG;
    }
}
