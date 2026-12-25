use crate::types::ADJ_MATRIX;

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
}
