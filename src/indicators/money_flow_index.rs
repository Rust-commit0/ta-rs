use std::fmt;
use crate::errors::{Result, TaError};
use crate::{Close, High, Low, Next, Period, Reset, Volume};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
/// Money Flow Index (MFI).
///
/// The MFI is an volume and price based oscillator which gives moneyflow over n periods.
/// MFI is used to measure buying and selling pressure.
/// MFI is also known as volume-weighted RSI.
///
/// # Formula
///
/// Typical Price(TP) = (High + Low + Close)/3
///
/// Money Flow(MF) = Typical Price x Volume
///
/// MF is positive when currennt TP is greater that previous period TP and
/// negative when current TP is less than preivous TP.
///
/// Positive money flow (PMF)- calculated by adding the money flow of all the days RMF is positive.
///
/// Negative money flow (NMF)- calculated by adding the money flow of all the days RMF is negative.
///
/// Money Flow Index(MFI) = PMF / (PMF + NMF) * 100
///
///
/// # Parameters
///
/// * _period_ - number of periods, integer greater than 0
///
/// # Example
///
/// ```
/// use ta::indicators::MoneyFlowIndex;
/// use ta::{Next, DataItem};
///
/// let mut mfi = MoneyFlowIndex::new(3).unwrap();
/// let di = DataItem::builder()
///             .high(3.0)
///             .low(1.0)
///             .close(2.0)
///             .open(1.5)
///             .volume(1000.0)
///             .build().unwrap();
/// mfi.next(&di);
///
/// ```
/// # Links
/// * [Money Flow Index, Wikipedia](https://en.wikipedia.org/wiki/Money_flow_index)
/// * [Money Flow Index, stockcharts](https://stockcharts.com/school/doku.php?id=chart_school:technical_indicators:money_flow_index_mfi)
#[doc(alias = "MFI")]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct MoneyFlowIndex {
    period: usize,
    index: usize,
    count: usize,
    previous_typical_price: f64,
    total_positive_money_flow: f64,
    total_negative_money_flow: f64,
    deque: Box<[f64]>,
}
impl MoneyFlowIndex {
    pub fn new(period: usize) -> Result<Self> {
        panic!("STUB: not implemented");
    }
}
impl Period for MoneyFlowIndex {
    fn period(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl<T: High + Low + Close + Volume> Next<&T> for MoneyFlowIndex {
    type Output = f64;
    fn next(&mut self, input: &T) -> f64 {
        panic!("STUB: not implemented");
    }
}
impl Default for MoneyFlowIndex {
    fn default() -> Self {
        panic!("STUB: not implemented");
    }
}
impl fmt::Display for MoneyFlowIndex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
impl Reset for MoneyFlowIndex {
    fn reset(&mut self) {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helper::*;
    #[test]
    fn test_new() {
        assert!(MoneyFlowIndex::new(0).is_err());
        assert!(MoneyFlowIndex::new(1).is_ok());
    }
    #[test]
    fn test_next_bar() {
        let mut mfi = MoneyFlowIndex::new(3).unwrap();
        let bar1 = Bar::new().high(3).low(1).close(2).volume(500.0);
        assert_eq!(round(mfi.next(& bar1)), 50.0);
        let bar2 = Bar::new().high(2.3).low(2.0).close(2.3).volume(1000.0);
        assert_eq!(round(mfi.next(& bar2)), 100.0);
        let bar3 = Bar::new().high(9).low(7).close(8).volume(200.0);
        assert_eq!(round(mfi.next(& bar3)), 100.0);
        let bar4 = Bar::new().high(5).low(3).close(4).volume(500.0);
        assert_eq!(round(mfi.next(& bar4)), 65.517);
        let bar5 = Bar::new().high(4).low(2).close(3).volume(5000.0);
        assert_eq!(round(mfi.next(& bar5)), 8.602);
        let bar6 = Bar::new().high(2).low(1).close(1.5).volume(6000.0);
        assert_eq!(round(mfi.next(& bar6)), 0.0);
        let bar7 = Bar::new().high(2).low(2).close(2).volume(7000.0);
        assert_eq!(round(mfi.next(& bar7)), 36.842);
        let bar8 = Bar::new().high(2).low(2).close(2).volume(7000.0);
        assert_eq!(round(mfi.next(& bar8)), 60.87);
    }
    #[test]
    fn test_reset() {
        let mut mfi = MoneyFlowIndex::new(3).unwrap();
        let bar1 = Bar::new().high(3).low(1).close(2).volume(500.0);
        let bar2 = Bar::new().high(2.3).low(2.0).close(2.3).volume(1000.0);
        assert_eq!(round(mfi.next(& bar1)), 50.0);
        assert_eq!(round(mfi.next(& bar2)), 100.0);
        mfi.reset();
        assert_eq!(round(mfi.next(& bar1)), 50.0);
        assert_eq!(round(mfi.next(& bar2)), 100.0);
    }
    #[test]
    fn test_default() {
        MoneyFlowIndex::default();
    }
    #[test]
    fn test_display() {
        let mfi = MoneyFlowIndex::new(10).unwrap();
        assert_eq!(format!("{}", mfi), "MFI(10)");
    }
}
