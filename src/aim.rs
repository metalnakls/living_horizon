//! Picking visual offline players without adding entities to the game world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Standing,
    Sitting,
    Sleeping,
}

/// First hit distance along a unit view ray, limited by reach and the nearest block.
pub fn hit(
    eye: [f64; 3],
    direction: [f64; 3],
    feet: [f64; 3],
    pose: Pose,
    reach: f64,
    block: f64,
) -> Option<f64> {
    if !eye
        .iter()
        .chain(direction.iter())
        .chain(feet.iter())
        .all(|n| n.is_finite())
        || !reach.is_finite()
        || !block.is_finite()
        || reach < 0.
        || block < 0.
    {
        return None;
    }
    let length = direction.iter().map(|n| n * n).sum::<f64>().sqrt();
    if (length - 1.).abs() > 1e-5 {
        return None;
    }
    let (half, height) = match pose {
        Pose::Standing => (0.4, 1.9),
        Pose::Sitting => (0.4, 1.3),
        Pose::Sleeping => (1.0, 0.5),
    };
    let min = [feet[0] - half, feet[1] + 0.05, feet[2] - half];
    let max = [feet[0] + half, feet[1] + height, feet[2] + half];
    let mut enter = 0f64;
    let mut exit = reach.min(block);
    for i in 0..3 {
        if direction[i].abs() < 1e-12 {
            if eye[i] < min[i] || eye[i] > max[i] {
                return None;
            }
        } else {
            let a = (min[i] - eye[i]) / direction[i];
            let b = (max[i] - eye[i]) / direction[i];
            enter = enter.max(a.min(b));
            exit = exit.min(a.max(b));
            if enter > exit {
                return None;
            }
        }
    }
    // A block at the same distance wins, as the original wall check does.
    (enter <= reach && enter < block && exit >= 0.).then_some(enter)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standing_hit_is_bounded_by_reach_and_wall() {
        let eye = [0., 65., 0.];
        let dir = [1., 0., 0.];
        let feet = [2., 64., 0.];
        assert!((hit(eye, dir, feet, Pose::Standing, 3., 3.).unwrap() - 1.6).abs() < 1e-9);
        assert!(hit(eye, dir, feet, Pose::Standing, 1., 3.).is_none());
        assert!(hit(eye, dir, feet, Pose::Standing, 3., 1.).is_none());
        assert!(hit(eye, [-1., 0., 0.], feet, Pose::Standing, 3., 3.).is_none());
    }
    #[test]
    fn pose_changes_pickable_height_and_sleeping_width() {
        let eye = [0., 65.5, 0.];
        let dir = [1., 0., 0.];
        let feet = [2., 64., 0.];
        assert!(hit(eye, dir, feet, Pose::Standing, 3., 3.).is_some());
        assert!(hit(eye, dir, feet, Pose::Sitting, 3., 3.).is_none());
        let eye = [0., 64.25, 0.9];
        assert!(hit(eye, dir, feet, Pose::Sleeping, 3., 3.).is_some());
        assert!(hit(eye, dir, feet, Pose::Standing, 3., 3.).is_none());
    }
    #[test]
    fn rejects_invalid_and_unnormalized_rays() {
        assert!(hit([0.; 3], [2., 0., 0.], [1., 0., 0.], Pose::Standing, 3., 3.).is_none());
        assert!(
            hit(
                [f64::NAN, 0., 0.],
                [1., 0., 0.],
                [1., 0., 0.],
                Pose::Standing,
                3.,
                3.
            )
            .is_none()
        );
        assert!(hit([0.; 3], [1., 0., 0.], [1., 0., 0.], Pose::Standing, 3., 0.).is_none());
    }
}
