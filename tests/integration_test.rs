use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use air1_monitor::{app::Air1App, config};

fn make_unique_tempdir() -> PathBuf {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!(
        "air1_monitor_tests_{}_{}",
        std::process::id(),
        now
    ));
    let _ = fs::create_dir_all(&base);
    base
}

#[test]
fn test_app_default_config_values() {
    // Test that default configuration has expected values
    let cfg = config::AppConfig::default();
    assert_eq!(cfg.mqtt.host, "localhost");
    assert_eq!(cfg.mqtt.port, 1883);
    assert!(!cfg.mqtt.tls);
    assert_eq!(cfg.mqtt.qos, 0);
    assert_eq!(cfg.mqtt.keepalive_secs, 30);
    assert!(!cfg.mqtt.remember_password);
}

#[test]
fn test_config_save_and_load_roundtrip() {
    // Use a unique temp directory for this test
    let base = make_unique_tempdir();
    let config_file = base.join("config.toml");

    // Create a config with specific values
    let mut cfg = config::AppConfig::default();
    cfg.mqtt.host = "test.example.com".to_string();
    cfg.mqtt.port = 8883;
    cfg.mqtt.tls = true;
    cfg.mqtt.keepalive_secs = 42;

    let paths = config::ConfigPaths {
        config_file: config_file.clone(),
    };

    // Save the config
    config::save(&paths, &cfg).expect("failed to write test config");

    // Load it back
    let loaded = config::load_or_default(&paths).expect("failed to load config");

    // Verify the values match
    assert_eq!(loaded.mqtt.host, "test.example.com");
    assert_eq!(loaded.mqtt.port, 8883);
    assert!(loaded.mqtt.tls);
    assert_eq!(loaded.mqtt.keepalive_secs, 42);

    // cleanup
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_config_file_permissions() {
    // Use a unique temp directory for this test
    let base = make_unique_tempdir();
    let config_file = base.join("config.toml");

    let cfg = config::AppConfig::default();
    let paths = config::ConfigPaths {
        config_file: config_file.clone(),
    };

    // Save the config
    config::save(&paths, &cfg).expect("failed to write test config");

    // Verify file was created
    assert!(config_file.exists());

    // On Unix, verify file permissions are restrictive (0o600)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = fs::metadata(&config_file).expect("failed to get metadata");
        let perms = metadata.permissions();
        let mode = perms.mode() & 0o777;
        assert_eq!(mode, 0o600, "config file should have 0o600 permissions");
    }

    // cleanup
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn test_app_default_status_is_empty() {
    // Test the default constructor produces an empty status
    let app = Air1App::default();
    assert!(
        app.status.is_empty(),
        "default app had non-empty status: {}",
        app.status
    );
}
