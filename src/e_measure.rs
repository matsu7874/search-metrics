use crate::f_measure::f_measure;

/// E-Measure (van Rijsbergen)
///
/// `E = 1 - F` の関係で定義される指標。値が小さいほど良い検索結果を表す。
/// `beta` は Recall を Precision の何倍重視するかを表す。
pub fn e_measure(precision: f64, recall: f64, beta: f64) -> f64 {
    1.0 - f_measure(precision, recall, beta)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_e_measure() {
        assert_eq!(e_measure(0.0, 0.0, 1.0), 1.0);
        assert_eq!(e_measure(1.0, 1.0, 1.0), 0.0);
        // E = 1 - F1
        assert_eq!(
            e_measure(0.6, 0.4, 1.0),
            1.0 - 2.0 * 0.6 * 0.4 / (0.6 + 0.4)
        );
        assert_eq!(e_measure(0.5, 0.5, 1.0), 0.5);
    }
}
