use super::*;
use crate::settings::RaceSettings;

fn race() -> Arc<Race> {
    let mut cfg = RaceSettings::default();
    cfg.rotorhazard.enabled = true;
    cfg.rotorhazard.address = "timer".into();
    Arc::new(Race {
        cfg: std::sync::RwLock::new(cfg),
        state: Default::default(),
        text_dir: std::env::temp_dir(),
        font: None,
    })
}

#[test]
fn urls() {
    assert_eq!(
        url("192.168.1.20"),
        "ws://192.168.1.20:5000/socket.io/?EIO=4&transport=websocket"
    );
    assert_eq!(
        url("timer.local:80"),
        "ws://timer.local:80/socket.io/?EIO=4&transport=websocket"
    );
}

#[test]
fn handshake_and_ping() {
    let r = race();
    let mut sync = Sync::default();
    assert_eq!(
        handle(r#"0{"sid":"x","pingInterval":25000}"#, 0, &mut sync, &r),
        vec!["40"]
    );
    let joined = handle(r#"40{"sid":"y"}"#, 0, &mut sync, &r);
    assert!(joined.iter().any(|m| m.contains("load_data")));
    assert!(r.info().timer.connected);
    assert_eq!(handle("2", 0, &mut sync, &r), vec!["3"]);
}

#[test]
fn race_clock_from_the_timers_clock() {
    let r = race();
    let mut sync = Sync::default();
    handle("40", 0, &mut sync, &r);
    // The timer's clock reads 1000 s now; the race started 12.5 s ago
    handle(r#"431[{"server_time_s":1000.0}]"#, 0, &mut sync, &r);
    handle(
        r#"42["race_status",{"race_status":1,"pi_starts_at_s":987.5}]"#,
        0,
        &mut sync,
        &r,
    );
    let clock = r.lines(Instant::now()).clock;
    assert!(clock.starts_with("0:12."), "{clock}");
}

#[test]
fn a_start_heard_before_the_clocks_compare_is_kept() {
    let r = race();
    let mut sync = Sync::default();
    handle("40", 0, &mut sync, &r);
    handle(
        r#"42["race_status",{"race_status":1,"pi_starts_at_s":95.0}]"#,
        0,
        &mut sync,
        &r,
    );
    handle(r#"42["pi_time",{"pi_time_s":100.0}]"#, 0, &mut sync, &r);
    assert!(r.lines(Instant::now()).clock.starts_with("0:05."));
}

#[test]
fn laps_for_the_seat() {
    let r = race();
    let mut sync = Sync::default();
    handle("40", 1, &mut sync, &r);
    let laps = r#"42["current_laps",{"current":{"node_index":[
        {"laps":[],"pilot":null},
        {"laps":[
            {"lap_number":0,"lap_time_formatted":"0:01.200","deleted":false},
            {"lap_number":1,"lap_time":21450,"lap_time_formatted":"0:21.450","deleted":false},
            {"lap_number":2,"lap_time":20880.4,"lap_time_formatted":"0:20.880","deleted":false},
            {"lap_number":3,"lap_time_formatted":"0:25.000","deleted":true}
        ],"fastest_lap_index":2,"pilot":{"callsign":"AeroKim"},"finished_flag":false}
    ]}}]"#;
    handle(laps, 1, &mut sync, &r);
    let info = r.info();
    assert_eq!(info.heat.laps, 2);
    assert_eq!(info.heat.last_lap.as_deref(), Some("0:20.880"));
    assert_eq!(info.heat.best_lap.as_deref(), Some("0:20.880"));
    assert_eq!(info.pilot, "AeroKim");
    assert_eq!(info.heat.last_lap_ms, Some(20_880));
    assert_eq!(info.heat.best_lap_ms, Some(20_880));
    assert_eq!(
        r.lines(Instant::now()).laps,
        "LAP 2  0:20.880  BEST 0:20.880"
    );
}

#[test]
fn heat_pilot_by_seat() {
    let r = race();
    let mut sync = Sync::default();
    handle("40", 2, &mut sync, &r);
    handle(
        r#"42["current_heat",{"heatNodes":{"0":{"callsign":"A"},"2":{"callsign":"김조종"}}}]"#,
        2,
        &mut sync,
        &r,
    );
    assert_eq!(r.pilot(), "김조종");
}
