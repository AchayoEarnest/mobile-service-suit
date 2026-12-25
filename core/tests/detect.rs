use suite_core::detect::*;

#[test]
fn parses_adb_states_and_properties() {
    let out = "* daemon started successfully\nList of devices attached\nABC123\tdevice\nXYZ789\tunauthorized\n\n";
    assert_eq!(parse_list(out), [("ABC123".into(), "device".into()), ("XYZ789".into(), "unauthorized".into())]);
    assert_eq!(prop("[ro.product.model]: [Pixel 8]\n", "ro.product.model"), "Pixel 8");
}

#[test]
fn finds_apple_modes_and_ignores_other_apple_hardware() {
    let json = r#"{"SPUSBDataType":[{"_name":"USB Bus","_items":[
      {"_name":"Apple Internal Keyboard","vendor_id":"apple_vendor_id","product_id":"0x027e"},
      {"_name":"iPhone","vendor_id":"0x05ac  (Apple Inc.)","product_id":"0x12a8","serial_num":"00008110AAAA1234"},
      {"_name":"Apple Mobile Device (Recovery Mode)","vendor_id":"apple_vendor_id","product_id":"0x1281","serial_num":"X 5678"}]}]}"#;
    let found = parse_apple(json);
    let modes: Vec<_> = found.iter().map(|d| (d.mode.as_str(), d.serial.as_str())).collect();
    assert_eq!(modes, [("Normal", "****1234"), ("Recovery", "****5678")]);
}
