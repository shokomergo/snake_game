use bevy::prelude::*;
 fn main(){
    App::new()
    .add_plugins(DefaultPlugins)
    .add_startup_system(setup)
    .add_system(move_square)
    .run();
 }

 fn setup(mut commands: Commands){
    commands.spawn(Camera2dBundle::default());

    commands.spawn(SpriteBundle {
        sprite: Sprite{
            color: Color::WHITE,
            custom_size: Some(Vec2::new(50.0, 50.0)),
            ..Default::default()
        },
        ..Default::default()
    })
    .insert(Movable);
 }

#[derive(Component)]
struct Movable;

 fn move_square(
    keyboard_input: Res<Input<KeyCode>>,
    mut query: Query<&mut Transform, With<Movable>>,
 ) {
    let mut transform  = query.single_mut();
    let speed = 10.0;

    if keyboard_input.pressed(KeyCode::Left) {
        transform.translation.x -= speed;
    }

    if keyboard_input.pressed(KeyCode::Right) {
        transform.translation.x += speed;
    }

    if keyboard_input.pressed(KeyCode::Up) {
        transform.translation.y += speed;
    }

    if keyboard_input.pressed(KeyCode::Down) {
        transform.translation.y -= speed;
    }
 }