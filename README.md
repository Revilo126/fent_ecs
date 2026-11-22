# Fent ECS

## What is it?

Fent ECS is purpose built for my own needs, I will support any one else who uses it though.

# Example

```rust
use fent_ecs::prelude::*;

let mut world = World::default();

#[derive(Resource)]
struct Origin {
    x: u32,
    y: u32,
}

fn reset_origin(mut o: ResMut<Origin>) {
    if o.x != 0 || o.y != 0 {
        o.x = 0;
        o.y = 0;
    }
}

world.insert_resource(Origin { x: 1, y: 4 });

let mut schedule = Schedule::default();
schedule.insert_system(reset_origin);

schedule.initialize(&mut world).unwrap();
schedule.run(&mut world);

let o = world
    .get_resource::<Origin>()
    .expect("Failed to retrieve \"Origin\" resource");

assert_eq!(o.x, 0);
assert_eq!(o.y, 0);
```


# Acknowledgements

Many characteristics of this ECS library are inspired from other notorious ones,
This mainly includes bevy_ecs and hecs.
