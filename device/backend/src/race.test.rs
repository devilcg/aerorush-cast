use super::*;

#[test]
fn clock_format() {
    assert_eq!(clock(0.0), "0:00.0");
    assert_eq!(clock(83.47), "1:23.4");
    assert_eq!(clock(-2.05), "-0:02.0");
    assert_eq!(clock(3600.0), "60:00.0");
}

#[test]
fn heat_clock_counts_down_then_up_then_stops() {
    let now = Instant::now();
    let mut heat = Heat {
        status: RaceStatus::Staging,
        started: Some(now + Duration::from_secs(3)),
        ..Default::default()
    };
    assert_eq!(heat_clock(&heat, now), "-0:03.0");
    heat.status = RaceStatus::Racing;
    assert_eq!(
        heat_clock(&heat, now + Duration::from_millis(13_250)),
        "0:10.2"
    );
    heat.status = RaceStatus::Done;
    heat.ended = Some(now + Duration::from_secs(63));
    assert_eq!(heat_clock(&heat, now + Duration::from_secs(99)), "1:00.0");
}

#[test]
fn rotorhazard_codes() {
    assert_eq!(RaceStatus::from_rotorhazard(0), RaceStatus::Ready);
    assert_eq!(RaceStatus::from_rotorhazard(1), RaceStatus::Racing);
    assert_eq!(RaceStatus::from_rotorhazard(2), RaceStatus::Done);
    assert_eq!(RaceStatus::from_rotorhazard(3), RaceStatus::Staging);
}

#[test]
fn filter_escaping() {
    assert_eq!(escape(Path::new("/a:b/c'd")), "/a\\:b/c\\'d");
}

#[test]
fn race_events() {
    let ready = Heat::default();
    let staging = Heat {
        status: RaceStatus::Staging,
        ..Default::default()
    };
    assert_eq!(staging.events(&ready), vec![RaceEvent::Started]);
    let racing = Heat {
        status: RaceStatus::Racing,
        ..Default::default()
    };
    // Staging to racing is the same race
    assert!(racing.events(&staging).is_empty());
    let lap1 = Heat {
        laps: 1,
        last_lap_ms: Some(21_450),
        best_lap_ms: Some(21_450),
        ..racing.clone()
    };
    assert_eq!(
        lap1.events(&racing),
        vec![RaceEvent::BestLap {
            number: 1,
            ms: 21_450
        }]
    );
    let slower = Heat {
        laps: 2,
        last_lap_ms: Some(23_000),
        ..lap1.clone()
    };
    assert!(slower.events(&lap1).is_empty());
    let done = Heat {
        status: RaceStatus::Done,
        ..slower.clone()
    };
    assert_eq!(done.events(&slower), vec![RaceEvent::Ended]);
}
