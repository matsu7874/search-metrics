/// Recall (再現率)
///
/// 適合文書全体(`num_relevant`)のうち、検索結果として取得できた適合文書の割合を返す。
pub fn recall(rel: &Vec<bool>, num_relevant: usize) -> f64 {
    if num_relevant == 0 {
        return 0.0;
    }
    let count_relevant = rel.iter().filter(|x| **x).count();
    count_relevant as f64 / num_relevant as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_recall() {
        assert_eq!(recall(&vec![true, false, true, false], 0), 0.0);
        assert_eq!(recall(&vec![true, true, true, true], 4), 1.0);
        assert_eq!(recall(&vec![true, false, true, false], 4), 0.5);
        assert_eq!(recall(&vec![true, false, true], 3), 2.0 / 3.0);
        assert_eq!(recall(&vec![false, false, false], 5), 0.0);
    }
}
