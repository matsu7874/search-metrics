/// F-Measure
///
/// Precision と Recall の重み付き調和平均を返す。
/// `beta` は Recall を Precision の何倍重視するかを表す。`beta == 1.0` のとき
/// F1 スコアに一致する。
pub fn f_measure(precision: f64, recall: f64, beta: f64) -> f64 {
    let b2 = beta * beta;
    let denom = b2 * precision + recall;
    if denom == 0.0 {
        return 0.0;
    }
    (1.0 + b2) * precision * recall / denom
}

/// F1 スコア (`beta == 1.0` の F-Measure)
pub fn f1(precision: f64, recall: f64) -> f64 {
    f_measure(precision, recall, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_f1() {
        assert_eq!(f1(0.0, 0.0), 0.0);
        assert_eq!(f1(1.0, 1.0), 1.0);
        assert_eq!(f1(0.6, 0.4), 2.0 * 0.6 * 0.4 / (0.6 + 0.4));
        assert_eq!(f1(0.5, 0.5), 0.5);
    }
    #[test]
    fn test_f_measure_beta() {
        // beta が大きいほど Recall を重視する
        assert_eq!(f_measure(0.6, 0.4, 1.0), f1(0.6, 0.4));
        assert_eq!(
            f_measure(0.6, 0.4, 2.0),
            (1.0 + 4.0) * 0.6 * 0.4 / (4.0 * 0.6 + 0.4)
        );
        assert_eq!(f_measure(0.0, 0.0, 2.0), 0.0);
    }
}
