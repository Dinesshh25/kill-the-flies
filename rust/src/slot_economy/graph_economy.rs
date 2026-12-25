use crate::types::{ADJ_MATRIX, EPSILON, FlyTier, GRAPH_NODES, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const NODE_COUNT: usize = 6;

fn validate_node(node: usize) -> Result<(), &'static str> {
    if node < NODE_COUNT {
        Ok(())
    } else {
        Err("Indeks node graf harus berada pada rentang 0..6")
    }
}

/// Menghitung derajat (jumlah tetangga langsung) pada node graf 6x6.
pub fn node_degree(node: usize) -> Result<u8, &'static str> {
    validate_node(node)?;
    Ok(ADJ_MATRIX[node].iter().sum())
}

/// Mengembalikan daftar indeks tetangga yang terhubung langsung ke `node`.
pub fn neighbors(node: usize) -> Result<Vec<usize>, &'static str> {
    validate_node(node)?;
    let list = ADJ_MATRIX[node]
        .iter()
        .enumerate()
        .filter_map(|(idx, &val)| if val == 1 { Some(idx) } else { None })
        .collect();
    Ok(list)
}

/// Memeriksa apakah terdapat tepi langsung antara node `from` dan `to`.
pub fn is_valid_edge(from: usize, to: usize) -> Result<bool, &'static str> {
    validate_node(from)?;
    validate_node(to)?;
    Ok(ADJ_MATRIX[from][to] == 1)
}

/// Mengalikan dua matriks 6x6 bertipe `u32`.
pub fn mat_mul_6x6(a: &[[u32; 6]; 6], b: &[[u32; 6]; 6]) -> [[u32; 6]; 6] {
    let mut out = [[0u32; 6]; 6];
    for i in 0..NODE_COUNT {
        for j in 0..NODE_COUNT {
            let mut sum = 0u32;
            for k in 0..NODE_COUNT {
                sum += a[i][k] * b[k][j];
            }
            out[i][j] = sum;
        }
    }
    out
}

/// Menghitung matriks A^2 untuk jumlah lintasan sepanjang 2 langkah.
pub fn adj_power_2() -> [[u32; 6]; 6] {
    let mut a = [[0u32; 6]; 6];
    for i in 0..NODE_COUNT {
        for j in 0..NODE_COUNT {
            a[i][j] = ADJ_MATRIX[i][j] as u32;
        }
    }
    mat_mul_6x6(&a, &a)
}

/// Memeriksa keterhubungan jalur antara `from` dan `to` memakai BFS.
pub fn has_path(from: usize, to: usize) -> Result<bool, &'static str> {
    validate_node(from)?;
    validate_node(to)?;
    if from == to {
        return Ok(true);
    }

    let mut visited = [false; NODE_COUNT];
    let mut queue = VecDeque::new();
    visited[from] = true;
    queue.push_back(from);

    while let Some(curr) = queue.pop_front() {
        for next in 0..NODE_COUNT {
            if ADJ_MATRIX[curr][next] == 1 && !visited[next] {
                if next == to {
                    return Ok(true);
                }
                visited[next] = true;
                queue.push_back(next);
            }
        }
    }
    Ok(false)
}

/// Menghitung vektor perpindahan mentah dari node `from` ke node `to`.
pub fn edge_vector(from: usize, to: usize) -> Result<Vec2, &'static str> {
    validate_node(from)?;
    validate_node(to)?;
    Ok(GRAPH_NODES[to].sub(GRAPH_NODES[from]))
}

/// Menghitung jarak Euclidean mentah antara node `from` dan `to`.
pub fn edge_distance(from: usize, to: usize) -> Result<f64, &'static str> {
    Ok(edge_vector(from, to)?.norm())
}

/// Menghitung vektor kecepatan dari node `from` ke `to` dengan kelajuan `speed`.
pub fn velocity_along_edge(from: usize, to: usize, speed: f64) -> Result<Vec2, &'static str> {
    if speed < 0.0 {
        return Err("Kecepatan tidak boleh negatif");
    }
    Ok(edge_vector(from, to)?.normalized().scale(speed))
}

/// Drop koin dasar per jenis lalat.
pub const COIN_DROP_BLACK: u64 = 2;
pub const COIN_DROP_FRUIT: u64 = 15;
pub const COIN_DROP_MUTANT: u64 = 150;

/// Mengembalikan drop koin dasar sebelum pengali bonus slot/mutasi.
pub fn base_coin_drop(tier: FlyTier) -> u64 {
    match tier {
        FlyTier::Black => COIN_DROP_BLACK,
        FlyTier::Fruit => COIN_DROP_FRUIT,
        FlyTier::Mutant => COIN_DROP_MUTANT,
    }
}

/// Mengembalikan drop koin dengan pengali bonus (`saturating_mul`).
pub fn coin_drop(tier: FlyTier, drop_multiplier: u32) -> u64 {
    base_coin_drop(tier).saturating_mul(drop_multiplier as u64)
}

/// Menghitung jumlah pukulan minimum untuk mengalahkan lalat dengan `dmg` tertentu.
pub fn hits_to_kill(tier: FlyTier, dmg: u32) -> Result<u32, &'static str> {
    if dmg == 0 {
        return Err("DMG harus lebih dari 0");
    }
    Ok(tier.max_hp().div_ceil(dmg))
}

/// Hasil penyelesaian SPL 2 variabel Ax = b beserta determinan dan residu.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Spl2VarResult {
    Unique {
        x: f64,
        y: f64,
        det: f64,
        residual_norm: f64,
    },
    Infinite {
        det: f64,
    },
    NoSolution {
        det: f64,
    },
}

/// Menyelesaikan sistem persamaan linear 2x2 Ax = b menggunakan aturan Cramer.
pub fn solve_spl_2x2(a: [[f64; 2]; 2], b: [f64; 2]) -> Spl2VarResult {
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    if det.abs() > EPSILON {
        let x = (b[0] * a[1][1] - b[1] * a[0][1]) / det;
        let y = (a[0][0] * b[1] - a[1][0] * b[0]) / det;
        let r0 = a[0][0] * x + a[0][1] * y - b[0];
        let r1 = a[1][0] * x + a[1][1] * y - b[1];
        let residual_norm = (r0 * r0 + r1 * r1).sqrt();
        Spl2VarResult::Unique {
            x,
            y,
            det,
            residual_norm,
        }
    } else if a[0][0].abs() <= EPSILON
        && a[0][1].abs() <= EPSILON
        && a[1][0].abs() <= EPSILON
        && a[1][1].abs() <= EPSILON
    {
        if b[0].abs() <= EPSILON && b[1].abs() <= EPSILON {
            Spl2VarResult::Infinite { det }
        } else {
            Spl2VarResult::NoSolution { det }
        }
    } else {
        let det_x = b[0] * a[1][1] - b[1] * a[0][1];
        let det_y = a[0][0] * b[1] - a[1][0] * b[0];
        if det_x.abs() <= EPSILON && det_y.abs() <= EPSILON {
            Spl2VarResult::Infinite { det }
        } else {
            Spl2VarResult::NoSolution { det }
        }
    }
}

/// Menyelesaikan contoh SPL target koin: x + y = target_flies, 2x + 15y = target_coins.
pub fn solve_coin_target_spl(target_flies: f64, target_coins: f64) -> Spl2VarResult {
    let a = [
        [1.0, 1.0],
        [COIN_DROP_BLACK as f64, COIN_DROP_FRUIT as f64],
    ];
    let b = [target_flies, target_coins];
    solve_spl_2x2(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_degrees_and_edges_match_adj_matrix() {
        let degrees: Vec<u8> = (0..NODE_COUNT).map(|n| node_degree(n).unwrap()).collect();
        assert_eq!(degrees, vec![2, 3, 3, 3, 3, 2]);
        assert_eq!(neighbors(0), Ok(vec![1, 2]));
        assert_eq!(is_valid_edge(0, 1), Ok(true));
        assert_eq!(is_valid_edge(4, 5), Ok(true));
        assert_eq!(is_valid_edge(0, 5), Ok(false));
        assert!(node_degree(6).is_err());
        assert!(neighbors(6).is_err());
        assert!(is_valid_edge(0, 6).is_err());
        assert!(is_valid_edge(6, 0).is_err());
    }

    #[test]
    fn adj_power_2_counts_two_step_paths() {
        let a2 = adj_power_2();
        let diag: Vec<u32> = (0..NODE_COUNT).map(|i| a2[i][i]).collect();
        assert_eq!(diag, vec![2, 3, 3, 3, 3, 2]);
        assert_eq!(a2[0][4], 1);
        assert_eq!(a2[1][4], 2);
        assert_eq!(a2[0][5], 0);
    }

    #[test]
    fn bfs_has_path_checks_connectivity_and_bounds() {
        assert_eq!(has_path(0, 5), Ok(true));
        assert_eq!(has_path(2, 2), Ok(true));
        assert!(has_path(6, 0).is_err());
        assert!(has_path(0, 6).is_err());
    }

    #[test]
    fn edge_vector_distance_and_velocity_follow_node_coords() {
        use crate::types::EPSILON;

        assert_eq!(edge_vector(0, 1), Ok(Vec2::new(310.0, -10.0)));
        assert_eq!(edge_vector(4, 5), Ok(Vec2::new(280.0, -20.0)));
        let d01 = edge_distance(0, 1).unwrap();
        assert!((d01 - (310.0_f64 * 310.0 + 10.0 * 10.0).sqrt()).abs() < EPSILON);

        let v = velocity_along_edge(0, 1, 100.0).unwrap();
        assert!((v.norm() - 100.0).abs() < EPSILON);
        assert!(velocity_along_edge(0, 1, -1.0).is_err());
        assert!(edge_vector(6, 0).is_err());
        assert!(edge_distance(0, 6).is_err());
        assert!(velocity_along_edge(0, 6, 10.0).is_err());
    }

    #[test]
    fn hits_to_kill_and_coin_drop_match_tier_values() {
        assert_eq!(hits_to_kill(FlyTier::Black, 1), Ok(5));
        assert_eq!(hits_to_kill(FlyTier::Fruit, 5), Ok(10));
        assert_eq!(hits_to_kill(FlyTier::Mutant, 15), Ok(34));
        assert!(hits_to_kill(FlyTier::Black, 0).is_err());
        assert_eq!(coin_drop(FlyTier::Mutant, 2), 300);
        assert_eq!(base_coin_drop(FlyTier::Black), COIN_DROP_BLACK);
        assert_eq!(base_coin_drop(FlyTier::Fruit), COIN_DROP_FRUIT);
        assert_eq!(base_coin_drop(FlyTier::Mutant), COIN_DROP_MUTANT);
    }

    #[test]
    fn solve_spl_2x2_handles_unique_and_boundary_cases() {
        match solve_coin_target_spl(10.0, 59.0) {
            Spl2VarResult::Unique {
                x,
                y,
                det,
                residual_norm,
            } => {
                assert!((x - 7.0).abs() < EPSILON);
                assert!((y - 3.0).abs() < EPSILON);
                assert!((det - 13.0).abs() < EPSILON);
                assert!(residual_norm < EPSILON);
            }
            other => panic!("diharapkan solusi unik, didapat {:?}", other),
        }

        assert!(matches!(
            solve_spl_2x2([[1.0, 1.0], [2.0, 2.0]], [5.0, 10.0]),
            Spl2VarResult::Infinite { det } if det.abs() <= EPSILON
        ));
        assert!(matches!(
            solve_spl_2x2([[1.0, 1.0], [2.0, 2.0]], [5.0, 11.0]),
            Spl2VarResult::NoSolution { det } if det.abs() <= EPSILON
        ));
        assert!(matches!(
            solve_spl_2x2([[0.0, 0.0], [0.0, 0.0]], [0.0, 0.0]),
            Spl2VarResult::Infinite { det } if det.abs() <= EPSILON
        ));
        assert!(matches!(
            solve_spl_2x2([[0.0, 0.0], [0.0, 0.0]], [1.0, 0.0]),
            Spl2VarResult::NoSolution { det } if det.abs() <= EPSILON
        ));
    }

    #[test]
    fn print_graph_spl_report_values() {
        let a2 = adj_power_2();
        let v_ab = edge_vector(0, 1).unwrap();
        let d_ab = edge_distance(0, 1).unwrap();
        let v_ef = edge_vector(4, 5).unwrap();
        let d_ef = edge_distance(4, 5).unwrap();
        let spl = solve_coin_target_spl(10.0, 59.0);

        assert_eq!(a2[0][4], 1);
        assert_eq!(a2[1][4], 2);
        assert!((d_ab - v_ab.norm()).abs() < EPSILON);
        assert!((d_ef - v_ef.norm()).abs() < EPSILON);
        assert!(matches!(
            spl,
            Spl2VarResult::Unique { x, y, det, residual_norm }
                if (x - 7.0).abs() < EPSILON
                && (y - 3.0).abs() < EPSILON
                && (det - 13.0).abs() < EPSILON
                && residual_norm < EPSILON
        ));

        println!("=== T01: ANGKA MENTAH GRAF 6x6 & SPL ===");
        println!("adj_power_2 = {:?}", a2);
        println!("edge A->B: vec=({}, {}), distance={}", v_ab.x, v_ab.y, d_ab);
        println!("edge E->F: vec=({}, {}), distance={}", v_ef.x, v_ef.y, d_ef);
        println!("solve_coin_target_spl(10.0, 59.0) = {:?}", spl);
    }
}
