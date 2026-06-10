/// Reciprocal Rank
///
/// 1 つのクエリに対する順位付き検索結果について、最初に出現する適合文書の
/// 順位の逆数を返す。適合文書が存在しない場合は 0 を返す。
pub fn reciprocal_rank(rel: &Vec<bool>) -> f64 {
    for (i, r) in rel.iter().enumerate() {
        if *r {
            return 1.0 / (i + 1) as f64;
        }
    }
    0.0
}

/// Mean Reciprocal Rank (MRR)
///
/// 複数クエリの Reciprocal Rank の平均を返す。
pub fn mean_reciprocal_rank(rels: &Vec<Vec<bool>>) -> f64 {
    if rels.is_empty() {
        return 0.0;
    }
    let sum: f64 = rels.iter().map(|rel| reciprocal_rank(rel)).sum();
    sum / rels.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_reciprocal_rank() {
        assert_eq!(reciprocal_rank(&vec![false, false]), 0.0);
        assert_eq!(reciprocal_rank(&vec![true, false, false]), 1.0);
        assert_eq!(reciprocal_rank(&vec![false, true, false]), 0.5);
        assert_eq!(reciprocal_rank(&vec![false, false, true]), 1.0 / 3.0);
    }
    #[test]
    fn test_mean_reciprocal_rank() {
        assert_eq!(mean_reciprocal_rank(&vec![]), 0.0);
        assert_eq!(
            mean_reciprocal_rank(&vec![
                vec![false, true, false],
                vec![true, false, false],
                vec![false, false, true]
            ]),
            (0.5 + 1.0 + 1.0 / 3.0) / 3.0
        );
    }
}
