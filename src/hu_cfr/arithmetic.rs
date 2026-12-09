use crate::cfr::CfrError;
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Sum {
    hi: f64,
    lo: f64,
}
impl Sum {
    pub fn add(&mut self, value: f64) -> Result<(), CfrError> {
        let hi = self.hi + value;
        let error = if self.hi.abs() >= value.abs() {
            (self.hi - hi) + value
        } else {
            (value - hi) + self.hi
        };
        let lo = self.lo + error;
        if !hi.is_finite() || !lo.is_finite() {
            return Err(CfrError::ArithmeticOverflow);
        }
        if error != 0.0 && lo == self.lo {
            return Err(CfrError::LostRequiredIncrement);
        }
        self.hi = hi;
        self.lo = lo;
        Ok(())
    }
    pub fn total(self) -> Result<f64, CfrError> {
        let v = self.hi + self.lo;
        if v.is_finite() {
            Ok(v)
        } else {
            Err(CfrError::ArithmeticOverflow)
        }
    }
}
pub(super) fn product(a: f64, b: f64) -> Result<f64, CfrError> {
    let v = a * b;
    if !v.is_finite() {
        Err(CfrError::ArithmeticOverflow)
    } else if a != 0.0 && b != 0.0 && v == 0.0 {
        Err(CfrError::NumericalDynamicRangeUnsupported)
    } else {
        Ok(v)
    }
}
pub(super) fn pair(a: f64, b: f64) -> Result<f64, CfrError> {
    let mut s = Sum::default();
    s.add(a)?;
    s.add(b)?;
    s.total()
}
