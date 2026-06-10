/// Average Precision (AP)
///
/// 1 つのクエリに対する順位付き検索結果について、適合文書が出現するたびの
/// Precision の平均を返す。分母は検索結果中の適合文書数とする。
pub fn average_precision(rel: &Vec<bool>) -> f64 {
    let num_relevant = rel.iter().filter(|x| **x).count();
    if num_relevant == 0 {
        return 0.0;
    }
    let mut hit = 0;
    let mut sum = 0.0;
    for (i, r) in rel.iter().enumerate() {
        if *r {
            hit += 1;
            sum += hit as f64 / (i + 1) as f64;
        }
    }
    sum / num_relevant as f64
}

/// Mean Average Precision (MAP)
///
/// 複数クエリの Average Precision の平均を返す。
pub fn mean_average_precision(rels: &Vec<Vec<bool>>) -> f64 {
    if rels.is_empty() {
        return 0.0;
    }
    let sum: f64 = rels.iter().map(|rel| average_precision(rel)).sum();
    sum / rels.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_average_precision() {
        assert_eq!(average_precision(&vec![false, false]), 0.0);
        assert_eq!(average_precision(&vec![true, true, true]), 1.0);
        // P@1=1, P@3=2/3, P@4=3/4 を適合数 3 で平均
        assert_eq!(
            average_precision(&vec![true, false, true, true]),
            (1.0 + 2.0 / 3.0 + 3.0 / 4.0) / 3.0
        );
    }
    #[test]
    fn test_mean_average_precision() {
        assert_eq!(mean_average_precision(&vec![]), 0.0);
        let ap0 = average_precision(&vec![true, false, true, true]);
        let ap1 = average_precision(&vec![false, true]);
        assert_eq!(
            mean_average_precision(&vec![
                vec![true, false, true, true],
                vec![false, true]
            ]),
            (ap0 + ap1) / 2.0
        );
    }
}
