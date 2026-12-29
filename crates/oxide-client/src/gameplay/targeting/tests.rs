use super::*;
use crate::{block, chunk::Chunk};
use std::sync::Arc;
#[test]
fn slab_reach_face_and_occlusion() {
    let mut t = Terrain::empty();
    t.chunks.insert((-1, 0), Chunk::new());
    t.chunks.insert((0, 0), Chunk::new());
    Arc::make_mut(t.chunks.get_mut(&(-1, 0)).unwrap()).set_block(
        IVec3::new(-1, 0, 0),
        block::SLAB,
        0,
    );
    t.set_remote_block(IVec3::new(2, 0, 0), block::STONE, 0);
    let o = DVec3::new(-3., 0.75, 0.5);
    assert!(pick(&t, None, o, DVec3::X, Instant::now()).is_none());
    let Some(Target::Block(h)) = pick(&t, None, o - DVec3::Y * 0.5, DVec3::X, Instant::now())
    else {
        panic!()
    };
    assert_eq!(h.pos.x, -1);
    assert_eq!(h.face, 4);
    assert_eq!(h.bounds.max.y, 0.5);
    assert!(pick(&t, None, o, DVec3::ZERO, Instant::now()).is_none());
}
#[test]
fn parallel_and_inside_rays_are_finite() {
    for (direction, face) in [
        (DVec3::X, 5),
        (DVec3::NEG_X, 4),
        (DVec3::Y, 1),
        (DVec3::NEG_Y, 0),
        (DVec3::Z, 3),
        (DVec3::NEG_Z, 2),
    ] {
        assert_eq!(
            ray_box(DVec3::splat(0.5), direction, BoundingBox::CUBE, 3.),
            Some((0.5, face))
        );
    }
    assert_eq!(
        ray_box(DVec3::splat(0.5), DVec3::X, BoundingBox::CUBE, 3.)
            .unwrap()
            .0,
        0.5
    );
    assert!(ray_box(DVec3::new(0., 2., 0.), DVec3::X, BoundingBox::CUBE, 3.).is_none());
}


fn mob(entities: &mut Entities, id: i32, kind: u8, position: DVec3, now: Instant) {
    entities
        .apply(
            crate::entities::Update::Spawn {
                id,
                kind: Kind::Mob(kind),
                position,
                yaw: 0.,
                pitch: 0.,
                metadata: Default::default(),
            },
            now,
        )
        .unwrap();
}

#[test]
fn touch_assist_finds_entity_near_finger() {
    let terrain = Terrain::empty();
    let now = Instant::now();
    let mut entities = Entities::default();
    mob(&mut entities, 7, 52, DVec3::new(0., 0., 3.), now);
    let origin = DVec3::new(0., 1., 0.);
    let direction = DVec3::new(0., 0.4, 1.);
    let project = |p: DVec3| -> Option<[f32; 2]> {
        Some([320. + p.x as f32 * 40., 240. - p.y as f32 * 40.])
    };
    // The ray misses the spider; a finger 12 px outside its projected box
    // still selects it at a 20 px aim radius.
    let aim = |pixel, radius| TouchAim {
        pixel,
        radius,
        project: &project,
    };
    assert_eq!(
        pick_touch(
            &terrain,
            Some(&entities),
            origin,
            direction,
            now,
            Some(aim([360., 250.], 20.)),
        ),
        Some(Target::Entity(7))
    );
    // Outside the touch radius the assist leaves the exact (empty) ray.
    assert_eq!(
        pick_touch(
            &terrain,
            Some(&entities),
            origin,
            direction,
            now,
            Some(aim([420., 250.], 20.)),
        ),
        None
    );
}

#[test]
fn touch_assist_rejects_walls_and_distance() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), Chunk::new());
    let now = Instant::now();
    let mut entities = Entities::default();
    mob(&mut entities, 7, 52, DVec3::new(0., 0., 3.), now);
    let origin = DVec3::new(0., 1., 0.);
    let direction = DVec3::new(0., 0.4, 1.);
    let project = |p: DVec3| -> Option<[f32; 2]> {
        Some([320. + p.x as f32 * 40., 240. - p.y as f32 * 40.])
    };
    let aim = TouchAim {
        pixel: [340., 250.],
        radius: 20.,
        project: &project,
    };
    // A wall between eye and spider blocks the assist.
    terrain.set_remote_block(IVec3::new(0, 0, 1), block::STONE, 0);
    let blocked = pick_touch(&terrain, Some(&entities), origin, direction, now, Some(aim));
    assert!(!matches!(blocked, Some(Target::Entity(7))));
    // Without the wall the spider wins.
    terrain = Terrain::empty();
    assert_eq!(
        pick_touch(
            &terrain,
            Some(&entities),
            origin,
            direction,
            now,
            Some(aim)
        ),
        Some(Target::Entity(7))
    );
    // A spider beyond 3 blocks is outside melee reach.
    let mut far = Entities::default();
    mob(&mut far, 8, 52, DVec3::new(0., 0., 4.5), now);
    assert_eq!(
        pick_touch(&terrain, Some(&far), origin, direction, now, Some(aim)),
        None
    );
}

#[test]
fn held_target_validation_tracks_state_reach_and_entity() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), Chunk::new());
    let now = Instant::now();
    terrain.set_remote_block(IVec3::new(0, 1, 2), block::STONE, 0);
    let origin = DVec3::new(0.5, 1.5, 0.5);
    let Some(Target::Block(hit)) =
        pick(&terrain, None, origin, DVec3::new(0., 0., 1.), now)
    else {
        panic!("expected the stone block")
    };
    assert_eq!(
        valid_target(&terrain, None, origin, now, Target::Block(hit)),
        Some(Target::Block(hit))
    );
    // The block was replaced by another state/blocks.
    terrain.set_remote_block(IVec3::new(0, 1, 2), block::DIRT, 0);
    assert!(valid_target(&terrain, None, origin, now, Target::Block(hit)).is_none());
    terrain.set_remote_block(IVec3::new(0, 1, 2), block::STONE, 0);
    // Walking far away drops the held target.
    let far = DVec3::new(0.5, 1.5, 8.);
    assert!(valid_target(&terrain, None, far, now, Target::Block(hit)).is_none());
    // Entities: alive and in reach is valid; removed or far is not.
    terrain.set_remote_block(IVec3::new(0, 1, 2), block::AIR, 0);
    let mut entities = Entities::default();
    mob(&mut entities, 9, 52, DVec3::new(0.5, 0., 2.5), now);
    assert_eq!(
        valid_target(&terrain, Some(&entities), origin, now, Target::Entity(9)),
        Some(Target::Entity(9))
    );
    let mut far = Entities::default();
    mob(&mut far, 10, 52, DVec3::new(0.5, 0., 8.), now);
    assert!(valid_target(&terrain, Some(&far), origin, now, Target::Entity(10)).is_none());
    entities.tracked.remove(&9);
    assert!(valid_target(&terrain, Some(&entities), origin, now, Target::Entity(9)).is_none());
}

#[test]
fn touch_assist_keeps_a_nearer_block_the_finger_actually_hits() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), Chunk::new());
    let now = Instant::now();
    // A stone floor in front of the spider: its top is nearer than the mob.
    terrain.set_remote_block(IVec3::new(0, 0, 1), block::STONE, 0);
    let mut entities = Entities::default();
    mob(&mut entities, 7, 52, DVec3::new(0., 0., 3.), now);
    let origin = DVec3::new(0., 2., 0.);
    // Finger ray lands on the stone top at z~1.67, nearer than the spider.
    let direction = DVec3::new(0., -0.6, 1.);
    let project = |p: DVec3| -> Option<[f32; 2]> {
        Some([320. + p.x as f32 * 40., 240. - p.y as f32 * 40.])
    };
    let aim = TouchAim {
        pixel: [340., 250.],
        radius: 20.,
        project: &project,
    };
    let target = pick_touch(&terrain, Some(&entities), origin, direction, now, Some(aim));
    assert!(matches!(target, Some(Target::Block(h)) if h.pos == IVec3::new(0, 0, 1)));
}

#[test]
fn held_target_stays_sticky_then_follows_centre_after_break() {
    let mut terrain = Terrain::empty();
    terrain.chunks.insert((0, 0), Chunk::new());
    let now = Instant::now();
    terrain.set_remote_block(IVec3::new(0, 1, 2), block::STONE, 0);
    terrain.set_remote_block(IVec3::new(2, 1, 2), block::DIRT, 0);
    let origin = DVec3::new(0.5, 1.5, 0.5);
    let forward = DVec3::new(0., 0., 1.);
    let Some(Target::Block(first)) = pick(&terrain, None, origin, forward, now) else {
        panic!("expected first block")
    };
    assert_eq!(first.pos, IVec3::new(0, 1, 2));
    // Panning the camera away keeps the originally touched block selected.
    assert_eq!(
        held_target(
            &terrain,
            None,
            origin,
            DVec3::new(-1., 0., 0.),
            now,
            Some(Target::Block(first))
        ),
        Some(Target::Block(first))
    );
    // Breaking it makes the held finger follow the centre aim to the next block.
    terrain.set_remote_block(IVec3::new(0, 1, 2), block::AIR, 0);
    let look = (DVec3::new(2.5, 1.5, 2.5) - origin).normalize();
    let next = held_target(&terrain, None, origin, look, now, Some(Target::Block(first)));
    assert!(matches!(next, Some(Target::Block(h)) if h.pos.x == 2));
}
