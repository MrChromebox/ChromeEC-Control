/// Interpolate a duty cycle from a 5 °C curve.
///
/// `array` holds duty values at 30, 35, … °C. Temperatures at or below 35 °C
/// use the first point. Temperatures at or above 85 °C are forced to 100%.
pub fn calculate_fan_percentage(temp: u16, array: Vec<u8>) -> u8 {
    if array.is_empty() {
        return 100;
    }
    if temp >= 85 {
        return 100;
    }
    if temp <= 35 {
        return array[0];
    }

    let last = array.len() - 1;
    let offset = (temp - 30) as usize;
    let index = (offset / 5).min(last);
    let next = (index + 1).min(last);
    let frac = (offset % 5) as f32 / 5.0;
    let start = array[index] as f32;
    let end = array[next] as f32;
    (start + (end - start) * frac).round().clamp(0.0, 100.0) as u8
}

pub fn validate_charge_limits(lower: i8, upper: i8) -> Result<(i8, i8), String> {
    if !(0..=100).contains(&lower) || !(0..=100).contains(&upper) {
        return Err("Charge limits must be between 0 and 100".into());
    }
    if lower > upper {
        return Err("Start limit must be less than or equal to stop limit".into());
    }
    Ok((lower, upper))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve() -> Vec<u8> {
        vec![0, 10, 25, 40, 60, 80, 95, 100, 100, 100, 100, 100]
    }

    #[test]
    fn eighty_five_is_full_speed() {
        assert_eq!(calculate_fan_percentage(85, curve()), 100);
        assert_eq!(calculate_fan_percentage(90, curve()), 100);
    }

    #[test]
    fn interpolates_between_points() {
        let duty = calculate_fan_percentage(37, curve());
        assert!(duty > 10 && duty < 25);
    }

    #[test]
    fn charge_limits_reject_inverted_range() {
        assert!(validate_charge_limits(80, 60).is_err());
        assert_eq!(validate_charge_limits(40, 80).unwrap(), (40, 80));
    }
}
