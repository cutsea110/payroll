use jiff::{
    civil::{Date, Weekday},
    ToSpan,
};
use std::{any::Any, ops::RangeInclusive};

use payroll_domain::PaymentSchedule;

#[derive(Debug, Clone, PartialEq)]
pub struct BiweeklySchedule;
impl PaymentSchedule for BiweeklySchedule {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn is_pay_date(&self, date: Date) -> bool {
        date.weekday() == Weekday::Friday && date.iso_week_date().week() % 2 == 0
    }
    fn get_pay_period(&self, pay_date: Date) -> RangeInclusive<Date> {
        pay_date.checked_sub(13.days()).unwrap()..=pay_date
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::Date;

    #[test]
    fn test_is_pay_date() {
        let bs = BiweeklySchedule;
        assert!(bs.is_pay_date(Date::new(2025, 1, 10).unwrap()));
        assert!(!bs.is_pay_date(Date::new(2025, 1, 11).unwrap()));
        assert!(!bs.is_pay_date(Date::new(2025, 1, 17).unwrap()));
        assert!(!bs.is_pay_date(Date::new(2025, 1, 23).unwrap()));
        assert!(bs.is_pay_date(Date::new(2025, 1, 24).unwrap()));
    }

    #[test]
    fn test_pay_period() {
        let bs = BiweeklySchedule;
        let pay_date = Date::new(2025, 1, 10).unwrap();
        let pay_period = bs.get_pay_period(pay_date);
        assert_eq!(
            pay_period,
            Date::new(2024, 12, 28).unwrap()..=Date::new(2025, 1, 10).unwrap()
        );
        let pay_date = Date::new(2025, 1, 24).unwrap();
        let pay_period = bs.get_pay_period(pay_date);
        assert_eq!(
            pay_period,
            Date::new(2025, 1, 11).unwrap()..=Date::new(2025, 1, 24).unwrap()
        );
    }
}
