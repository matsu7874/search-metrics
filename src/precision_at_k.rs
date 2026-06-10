/// Precision at k-th (P@k)
///
/// 検索結果の上位 `k` 件のうち適合した文書の割合を返す。
/// `k` が検索結果の件数を上回る場合でも、分母は `k` のままとする。
pub fn precision_at_k(rel: &Vec<bool>, k: usize) -> f64 {
    if k == 0 {
        return 0.0;
    }
    let n = std::cmp::min(k, rel.len());
    let count_relevant = rel[0..n].iter().filter(|x| **x).count();
    count_relevant as f64 / k as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_precision_at_k() {
        assert_eq!(precision_at_k(&vec![true, false, true, true, false], 0), 0.0);
        assert_eq!(precision_at_k(&vec![true, false, true, true, false], 1), 1.0);
        assert_eq!(precision_at_k(&vec![true, false, true, true, false], 2), 0.5);
        assert_eq!(
            precision_at_k(&vec![true, false, true, true, false], 3),
            2.0 / 3.0
        );
        assert_eq!(precision_at_k(&vec![true, false, true, true, false], 4), 0.75);
        // k が結果件数を上回る場合、分母は k のまま
        assert_eq!(precision_at_k(&vec![true, true], 4), 0.5);
    }
}
