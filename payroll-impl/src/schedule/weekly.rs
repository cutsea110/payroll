use jiff::{
    civil::{Date, Weekday},
    ToSpan,
};
use std::{any::Any, ops::RangeInclusive};

use payroll_domain::PaymentSchedule;

#[derive(Debug, Clone, PartialEq)]
pub struct WeeklySchedule;
impl PaymentSchedule for WeeklySchedule {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn is_pay_date(&self, date: Date) -> bool {
        date.weekday() == Weekday::Friday
    }
    fn get_pay_period(&self, pay_date: Date) -> RangeInclusive<Date> {
        pay_date.checked_sub(6.days()).unwrap()..=pay_date
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::Date;

    #[test]
    fn test_is_pay_date() {
        let ws = WeeklySchedule;
        assert!(ws.is_pay_date(Date::new(2025, 1, 10).unwrap()));
        assert!(!ws.is_pay_date(Date::new(2025, 1, 11).unwrap()));
        assert!(ws.is_pay_date(Date::new(2025, 1, 17).unwrap()));
        assert!(!ws.is_pay_date(Date::new(2025, 1, 23).unwrap()));
        assert!(ws.is_pay_date(Date::new(2025, 1, 24).unwrap()));
    }

    #[test]
    fn test_pay_period() {
        let ws = WeeklySchedule;
        let pay_date = Date::new(2025, 1, 10).unwrap();
        let pay_period = ws.get_pay_period(pay_date);
        assert_eq!(
            pay_period,
            Date::new(2025, 1, 4).unwrap()..=Date::new(2025, 1, 10).unwrap()
        );
        let pay_date = Date::new(2025, 1, 24).unwrap();
        let pay_period = ws.get_pay_period(pay_date);
        assert_eq!(
            pay_period,
            Date::new(2025, 1, 18).unwrap()..=Date::new(2025, 1, 24).unwrap()
        );
    }
}
