use challenge_18::{Temperature, celsius_to_fahrenheit, fahrenheit_to_celsius, round_to};

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn celsius_to_fahrenheit_known_points() {
    for (celsius, fahrenheit) in [
        (0.0, 32.0),
        (100.0, 212.0),
        (37.0, 98.6),
        (20.0, 68.0),
        (-40.0, -40.0),
        (-273.15, -459.67),
        (25.5, 77.9),
    ] {
        assert_close(celsius_to_fahrenheit(celsius), fahrenheit);
    }
}

#[test]
fn fahrenheit_to_celsius_known_points() {
    for (fahrenheit, celsius) in [
        (32.0, 0.0),
        (212.0, 100.0),
        (98.6, 37.0),
        (68.0, 20.0),
        (-40.0, -40.0),
        (-459.67, -273.15),
        (77.9, 25.5),
    ] {
        assert_close(fahrenheit_to_celsius(fahrenheit), celsius);
    }
}

#[test]
fn converting_there_and_back_returns_the_original() {
    for celsius in [-273.15, -40.0, 0.0, 21.7, 1_000.0] {
        assert_close(
            fahrenheit_to_celsius(celsius_to_fahrenheit(celsius)),
            celsius,
        );
    }
}

#[test]
fn round_to_decimal_places() {
    assert_eq!(round_to(12.345, 2), 12.35);
    assert_eq!(round_to(12.344, 2), 12.34);
    assert_eq!(round_to(12.345, 1), 12.3);
    assert_eq!(round_to(12.345, 0), 12.0);
    assert_eq!(round_to(12.5, 0), 13.0, "halfway rounds away from zero");
}

#[test]
fn round_to_negative_numbers() {
    assert_eq!(round_to(-12.345, 2), -12.35);
    assert_eq!(round_to(-12.5, 0), -13.0);
    assert_eq!(round_to(celsius_to_fahrenheit(37.0), 1), 98.6);
}

#[test]
fn temperature_converts_between_all_units() {
    let boiling = Temperature::Celsius(100.0);
    assert_close(boiling.to_fahrenheit(), 212.0);
    assert_close(boiling.to_kelvin(), 373.15);

    let cold = Temperature::Fahrenheit(-40.0);
    assert_close(cold.to_celsius(), -40.0);
    assert_close(cold.to_kelvin(), 233.15);

    let zero = Temperature::Kelvin(0.0);
    assert_close(zero.to_celsius(), -273.15);
    assert_close(zero.to_fahrenheit(), -459.67);
}

#[test]
fn converting_to_the_same_unit_changes_nothing() {
    assert_close(Temperature::Celsius(21.5).to_celsius(), 21.5);
    assert_close(Temperature::Fahrenheit(70.0).to_fahrenheit(), 70.0);
    assert_close(Temperature::Kelvin(300.0).to_kelvin(), 300.0);
}

#[test]
fn nothing_is_colder_than_absolute_zero() {
    assert!(Temperature::Kelvin(0.0).is_physical());
    assert!(Temperature::Celsius(-273.15).is_physical());
    assert!(Temperature::Fahrenheit(-459.67).is_physical());
    assert!(!Temperature::Kelvin(-0.5).is_physical());
    assert!(!Temperature::Celsius(-300.0).is_physical());
    assert!(!Temperature::Fahrenheit(-460.0).is_physical());
}

#[test]
fn temperatures_display_with_their_unit() {
    assert_eq!(Temperature::Celsius(36.6).to_string(), "36.6 °C");
    assert_eq!(Temperature::Celsius(-40.0).to_string(), "-40.0 °C");
    assert_eq!(Temperature::Fahrenheit(98.6).to_string(), "98.6 °F");
    assert_eq!(Temperature::Kelvin(300.0).to_string(), "300.0 K");
}
