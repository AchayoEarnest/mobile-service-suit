use suite_core::detect::parse_windows_apple;

#[test]
fn reads_apple_usb_entries_once() {
    let json = r#"[{"InstanceId":"USB\\VID_05AC&PID_12A8\\0000AAAA1234"},
      {"InstanceId":"USB\\VID_05AC&PID_12A8&MI_00\\6&1"},
      {"InstanceId":"USB\\VID_05AC&PID_0250\\KEYBOARD"}]"#;
    let found = parse_windows_apple(json);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].mode.as_str(), found[0].serial.as_str()), ("Normal", "****1234"));
    assert_eq!(parse_windows_apple(r#"{"InstanceId":"USB\\VID_05AC&PID_1227\\X9999"}"#)[0].mode, "DFU");
}
