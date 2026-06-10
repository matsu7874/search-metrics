/// Precision (適合率)
///
/// 検索結果のうち適合した文書の割合を返す。
pub fn precision(rel: &Vec<bool>) -> f64 {
    if rel.is_empty() {
        return 0.0;
    }
    let count_relevant = rel.iter().filter(|x| **x).count();
    count_relevant as f64 / rel.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_precision() {
        assert_eq!(precision(&vec![]), 0.0);
        assert_eq!(precision(&vec![true, true, true, true]), 1.0);
        assert_eq!(precision(&vec![false, false, false, false]), 0.0);
        assert_eq!(precision(&vec![true, false, true, false]), 0.5);
        assert_eq!(precision(&vec![true, false, true]), 2.0 / 3.0);
    }
}
