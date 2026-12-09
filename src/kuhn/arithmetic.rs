//! Checked short reductions only; long-lived accumulators remain PE5.2's.
use crate::cfr::CfrError;

pub(super) fn product(a: f64, b: f64) -> Result<f64, CfrError> {
    let value = a * b;
    if !value.is_finite() {
        return Err(CfrError::ArithmeticOverflow);
    }
    if a != 0.0 && b != 0.0 && value == 0.0 {
        return Err(CfrError::NumericalDynamicRangeUnsupported);
    }
    Ok(value)
}

pub(super) fn sum(values: impl IntoIterator<Item = f64>) -> Result<f64, CfrError> {
    let mut hi = 0.0_f64;
    let mut lo = 0.0_f64;
    for value in values {
        let next = hi + value;
        let error = if hi.abs() >= value.abs() {
            (hi - next) + value
        } else {
            (value - next) + hi
        };
        let residual = lo + error;
        if !next.is_finite() || !residual.is_finite() {
            return Err(CfrError::ArithmeticOverflow);
        }
        if error != 0.0 && residual == lo {
            return Err(CfrError::LostRequiredIncrement);
        }
        hi = next;
        lo = residual;
    }
    let total = hi + lo;
    if total.is_finite() {
        Ok(total)
    } else {
        Err(CfrError::ArithmeticOverflow)
    }
}
