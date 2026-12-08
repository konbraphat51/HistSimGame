//! Light-lag, relativistic transit and interstellar-trade interest formulas of the colony lab (SpaceAndXenology.md §6, §16).

/// One-way lags below one week are treated as near-real-time (Mars-class links).
pub const NEAR_REAL_TIME_YEARS: f64 = 1.0 / 52.0;
/// Decision window of a typical economic decision (trade pricing: months), in years.
pub const DECISION_WINDOW_YEARS: f64 = 0.25;
/// Minutes per Julian year.
pub const MINUTES_PER_YEAR: f64 = 525_960.0;

/// Lorentz factor for a speed `beta` = v/c in [0, 1).
pub fn lorentz_gamma(beta: f64) -> f64 {
    1.0 / (1.0 - beta * beta).sqrt()
}

/// One-way signal delay in years for a distance in light years (light travels 1 ly per year).
pub fn light_lag_years(distance_ly: f64) -> f64 {
    distance_ly
}

/// Year at which something sent at `sent_year` over a link with `lag_years` is delivered.
pub fn delivery_year(sent_year: f64, lag_years: f64) -> f64 {
    if lag_years < NEAR_REAL_TIME_YEARS {
        sent_year
    } else {
        sent_year + lag_years
    }
}

/// Home control share c = 1/(1+rho) with responsiveness ratio rho = round-trip lag / decision window.
pub fn home_control_share(lag_years: f64) -> f64 {
    1.0 / (1.0 + 2.0 * lag_years / DECISION_WINDOW_YEARS)
}

/// Common-frame ("Earth-time") duration of a trip of `distance_ly` at speed `beta`.
pub fn earth_transit_years(distance_ly: f64, beta: f64) -> f64 {
    distance_ly / beta
}

/// Proper time (ship clock) elapsed on the trip: Earth-time divided by gamma.
pub fn ship_transit_years(distance_ly: f64, beta: f64) -> f64 {
    earth_transit_years(distance_ly, beta) / lorentz_gamma(beta)
}

/// Value multiplier of goods carried for `years` at interest `rate`: e^(rT).
pub fn landed_cost_multiplier(rate: f64, years: f64) -> f64 {
    (rate * years).exp()
}

/// Present value of `value` received after `years` at interest `rate`.
pub fn present_value(value: f64, rate: f64, years: f64) -> f64 {
    value / landed_cost_multiplier(rate, years)
}

/// Pricing of one interstellar shipment, comparing the correct and the tempting wrong clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransitQuote {
    /// Distance in light years.
    pub distance_ly: f64,
    /// Ship speed as a fraction of c.
    pub beta: f64,
    /// Lorentz factor of the ship.
    pub gamma: f64,
    /// Trip duration in the common (Earth/colony) frame, years.
    pub earth_years: f64,
    /// Trip duration on the ship clock, years.
    pub ship_years: f64,
    /// Annual interest rate (fraction).
    pub rate: f64,
    /// Landed-cost multiplier using Earth-time (Krugman's answer for stationary traders).
    pub earth_multiplier: f64,
    /// Multiplier a naive ship-clock calculation would give (wrong).
    pub ship_clock_multiplier: f64,
    /// Multiplier for information sent at light speed (no mass, copied on arrival).
    pub information_multiplier: f64,
}

/// Prices a shipment; `fixed_years` overrides the trip time for in-system transfers (e.g. Hohmann to Mars).
pub fn quote_transit(
    distance_ly: f64,
    beta: f64,
    rate: f64,
    fixed_years: Option<f64>,
) -> TransitQuote {
    let (earth_years, ship_years, gamma) = match fixed_years {
        Some(years) => (years, years, 1.0),
        None => (
            earth_transit_years(distance_ly, beta),
            ship_transit_years(distance_ly, beta),
            lorentz_gamma(beta),
        ),
    };
    TransitQuote {
        distance_ly,
        beta,
        gamma,
        earth_years,
        ship_years,
        rate,
        earth_multiplier: landed_cost_multiplier(rate, earth_years),
        ship_clock_multiplier: landed_cost_multiplier(rate, ship_years),
        information_multiplier: landed_cost_multiplier(rate, light_lag_years(distance_ly)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamma_at_half_c_is_1_1547() {
        assert!((lorentz_gamma(0.5) - 1.154_700_5).abs() < 1e-6);
        assert!((lorentz_gamma(0.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn ship_time_is_earth_time_over_gamma() {
        let earth = earth_transit_years(11.9, 0.5);
        let ship = ship_transit_years(11.9, 0.5);
        assert!((earth - 23.8).abs() < 1e-9);
        assert!((ship - 23.8 / 1.154_700_5).abs() < 1e-5);
    }

    #[test]
    fn krugman_table_values_match_the_design_doc() {
        // SpaceAndXenology.md §16: 3 % over 10 yr = 1.35x, 5 % over 50 yr = 12x.
        assert!((landed_cost_multiplier(0.03, 10.0) - 1.35).abs() < 0.01);
        assert!((landed_cost_multiplier(0.05, 50.0) - 12.18).abs() < 0.05);
        assert!((landed_cost_multiplier(0.05, 100.0) - 148.4).abs() < 0.5);
    }

    #[test]
    fn ship_clock_interest_understates_the_earth_frame_cost() {
        let quote = quote_transit(11.9, 0.5, 0.05, None);
        assert!(quote.ship_clock_multiplier < quote.earth_multiplier);
        assert!(
            (present_value(quote.earth_multiplier, 0.05, quote.earth_years) - 1.0).abs() < 1e-9
        );
    }

    #[test]
    fn near_real_time_links_deliver_immediately() {
        assert_eq!(delivery_year(2200.0, 2.4e-5), 2200.0);
        assert_eq!(delivery_year(2200.0, 4.37), 2204.37);
    }

    #[test]
    fn control_share_collapses_with_lag() {
        assert!(home_control_share(2.4e-5) > 0.99);
        assert!(home_control_share(4.37) < 0.05);
    }
}
