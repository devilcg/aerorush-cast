use super::*;

#[test]
fn defaults_are_valid() {
    RaceSettings::default().validate().unwrap();
}

#[test]
fn korean_pilot_names_are_fine() {
    let s = RaceSettings {
        pilot: "김에어로".into(),
        ..Default::default()
    };
    s.validate().unwrap();
}

#[test]
fn rejects_long_names_and_bad_seats() {
    let long = RaceSettings {
        pilot: "가".repeat(MAX_PILOT_CHARS + 1),
        ..Default::default()
    };
    assert!(long.validate().is_err());
    let mut seat = RaceSettings::default();
    seat.rotorhazard.seat = 9;
    assert!(seat.validate().is_err());
}

#[test]
fn addresses() {
    assert!(validate_address("192.168.4.1").is_ok());
    assert!(validate_address("timer.local:5000").is_ok());
    assert!(validate_address("http://timer").is_err());
    assert!(validate_address("timer:abc").is_err());
    assert!(validate_address("").is_err());
}

#[test]
fn enabled_rotorhazard_needs_an_address() {
    let mut s = RaceSettings::default();
    s.rotorhazard.enabled = true;
    assert!(s.validate().is_err());
    s.rotorhazard.address = "10.0.0.5:5000".into();
    s.validate().unwrap();
}
