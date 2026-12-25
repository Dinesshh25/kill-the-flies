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
}
