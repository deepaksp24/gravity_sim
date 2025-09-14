use bevy::prelude::*;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update,(gravity_on_object,reset_object))
        .run();
}
const GRAVITY:f32 = -980.;
const GROUND:f32 = -100.;
#[derive(Component)]
struct Object;

#[derive(Component)]
 struct Velocity {
     x: f32,
     y: f32,
}

#[derive(Component)]
 struct OnGround(bool);

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((Sprite{
        color:Color::srgb(0.,1.,0.),
        custom_size:Some(Vec2::new(100.,40.)),
        anchor:bevy::sprite::Anchor::TopCenter,
        ..Default::default()
    },Transform::from_translation(Vec3::new(0.,GROUND,0.)),));

    commands.spawn((Sprite {
        color: Color::srgb(0., 0., 1.),
        custom_size: Some(Vec2::new(20., 20.)),
        anchor:bevy::sprite::Anchor::BottomCenter,
        ..default()
    },
    Transform::from_translation(Vec3::new(0.,400.,0.)),
        Velocity { x: 0., y: 0. },
        Object,
        OnGround(false),
    ));
}
fn gravity_on_object(time:Res<Time>,mut query:Query<(&mut Velocity,&mut Transform,&mut OnGround), With<Object>>) {
    for (mut velocity,mut transform,mut on_ground) in query.iter_mut() {
        if !on_ground.0  {
            velocity.y +=GRAVITY *time.delta_secs();
        }
        // transform.translation.x += velocity.x * time.delta_secs();
        transform.translation.y += velocity.y * time.delta_secs();

        let object_bottom = transform.translation.y;

        if object_bottom <= GROUND {
            transform.translation.y = GROUND;
            velocity.y = 0.;
            on_ground.0 = true;
        }
        else {
            on_ground.0 = false;
        }

        // if velocity.y > -600.0{
        //     velocity.y -= 600.0;
        // }
    }
}
fn reset_object(keyboard_input: Res<ButtonInput<KeyCode>>,mut query:Query<(&mut  Velocity,&mut Transform,&mut OnGround),With<Object>>){
    if keyboard_input.just_pressed(KeyCode::Space){
        for (mut velocity,mut transform,mut on_ground) in query.iter_mut() {
            transform.translation.y = 400.;
            velocity.y = 0.;
            on_ground.0 = false;
        }
    }
}