use super::fov::detect_cursor;
use super::steering::combine_motion;
use super::{
    det2, det2_by_row_reduction, line_intersection_cramer, project_wall_slide, FlyAgent, FovRegion,
    FruitAttraction,
};
use crate::slot_economy::economy::tool_spec;
use crate::types::{FlyState, FlyTier, FruitKind, ToolKind, Vec2, EPSILON};

#[test]
fn print_t02_determinant_and_cramer() {
    println!("T02 | Bab 4.2 | Determinan dan aturan Cramer");
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    println!("Alat | panjang x lebar [px] | L manual [px^2] | kofaktor | reduksi baris");
    println!("T = R(30 deg) diag(panjang penuh, lebar penuh), L = abs(det(T))");
    for (kind, label) in [
        (ToolKind::Hand, "Tangan"),
        (ToolKind::Swatter, "Pemukul"),
        (ToolKind::Spray, "Semprotan"),
    ] {
        let spec = tool_spec(kind);
        let length = 2.0 * spec.half_length;
        let width = 2.0 * spec.half_width;
        let matrix = [[cos * length, -sin * width], [sin * length, cos * width]];
        let manual = length * width;
        let cofactor = det2(matrix).abs();
        let reduction = det2_by_row_reduction(matrix).abs();
        println!(
            "{label} | {length:.0} x {width:.0} | {manual:.6} | {cofactor:.6} | {reduction:.6}"
        );
        assert!((cofactor - manual).abs() < EPSILON);
        assert!((reduction - manual).abs() < EPSILON);
    }

    let fly = Vec2::new(2.0, 1.0);
    let fly_direction = Vec2::new(2.0, 1.0);
    let swing = Vec2::new(8.0, 1.0);
    let swing_direction = Vec2::new(-1.0, 1.0);
    let manual = Vec2::new(6.0, 3.0);
    let point = line_intersection_cramer(fly, fly_direction, swing, swing_direction).unwrap();
    let error = point.sub(manual).norm();
    println!("Cramer [[2, 1], [1, -1]] (t, u) = (6, 0) untuk vektor arah mentah");
    println!("det(A) = -3, det(A_t) = -6, det(A_u) = -6, t = u = 2");
    println!(
        "Titik potong manual = (6, 3), program = ({:.6}, {:.6}), galat = {error:.3e}",
        point.x, point.y
    );
    assert!(error < EPSILON);
}

#[test]
fn print_t07_fov_scaling_and_wall_projection() {
    println!("T07 | Bab 4.3 | Dot product, cross product, scaling, proyeksi");
    let pos = Vec2::new(500.0, 300.0);
    let heading = Vec2::new(1.0, 0.0);
    println!("Arah hadap = (1, 0), vektor ke kursor dibagi jarak 50 px");
    for (offset, region, manual_dot) in [
        (Vec2::new(30.0, 40.0), FovRegion::Front, 0.6),
        (Vec2::new(-30.0, 40.0), FovRegion::Rear, -0.6),
    ] {
        let cursor = pos.add(offset);
        let detected = detect_cursor(pos, heading, cursor).unwrap();
        println!("{region:?} | dot manual = {manual_dot:.6}, program = {:.6} | cross_z manual = 0.800000, program = {:.6}", detected.dot, detected.cross_z);
        println!(
            "Arah kabur program = ({:.6}, {:.6})",
            detected.escape_direction.x, detected.escape_direction.y
        );
        assert_eq!(detected.region, region);
        assert!((detected.distance - 50.0).abs() < EPSILON);
        assert!((detected.dot - manual_dot).abs() < EPSILON);
        assert!((detected.cross_z - 0.8).abs() < EPSILON);
    }

    let mut fly = FlyAgent::new(1, FlyTier::Black, 0, 1).unwrap();
    fly.snap.pos = pos;
    fly.heading = heading;
    fly.update(0.1, Some(pos.add(Vec2::new(30.0, 40.0))));
    let speed = fly.snap.vel.norm();
    let distance = fly.snap.pos.sub(pos).norm();
    println!("Scaling | kelajuan manual = 290 px/s, program = {speed:.6} px/s | jarak 0.1 s manual = 29 px, program = {distance:.6} px");
    assert_eq!(fly.snap.state, FlyState::Fleeing);
    assert!((speed - 290.0).abs() < EPSILON);
    assert!((distance - 29.0).abs() < EPSILON);

    let velocity = Vec2::new(-120.0, 80.0);
    let normal = Vec2::new(2.0, 0.0);
    let slide = project_wall_slide(velocity, normal);
    println!("Proyeksi | v = (-120, 80), n = (2, 0) | v - n(v dot n)/(n dot n)");
    println!(
        "Hasil manual = (0, 80), program = ({:.6}, {:.6}), v_hasil dot n = {:.6}",
        slide.x,
        slide.y,
        slide.dot(normal)
    );
    assert!(slide.sub(Vec2::new(0.0, 80.0)).norm() < EPSILON);
    assert!(slide.dot(normal).abs() < EPSILON);
}

#[test]
fn print_t08_linear_combination() {
    println!("T08 | Bab 4.6 | Kombinasi linear di R^2");
    let path = Vec2::new(1.0, 0.0);
    let escape = Vec2::new(-0.6, -0.8);
    let fruit = FruitAttraction {
        kind: FruitKind::Watermelon,
        pos: Vec2::new(0.0, 100.0),
    };
    let fruit_pull = fruit.pull(Vec2::ZERO, FlyTier::Black);
    let combined = combine_motion(path, fruit_pull, Some(escape));
    let error = combined.sub(Vec2::new(-0.4, -0.575)).norm();
    let direction = combined.normalized();
    println!("Arah graf = (1, 0), arah buah = (0, 1), arah kabur = (-0.6, -0.8)");
    println!("Bobot kabur = 1, bobot graf = 0.2, bobot buah = 3 x 0.15 x 0.5 = 0.225");
    println!(
        "Jumlah manual = (-0.400000, -0.575000), program = ({:.6}, {:.6}), galat = {error:.3e}",
        combined.x, combined.y
    );
    println!(
        "Arah setelah normalisasi = ({:.6}, {:.6}), norma = {:.6}",
        direction.x,
        direction.y,
        direction.norm()
    );
    assert!(error < EPSILON);
    assert!((direction.norm() - 1.0).abs() < EPSILON);
}
