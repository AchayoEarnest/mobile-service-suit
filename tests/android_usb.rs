use suite_core::detect::parse_android_usb;

#[test]
fn finds_phones_and_ignores_other_hardware() {
    let json = r#"{"SPUSBDataType":[{"_name":"USB Bus","_items":[
      {"_name":"SAMSUNG_Android","vendor_id":"0x04e8  (Samsung Electronics Co., Ltd.)","product_id":"0x6860","serial_num":"R58ABCD1234"},
      {"_name":"Portable SSD T7","vendor_id":"0x04e8","product_id":"0x4001"},
      {"_name":"2.4G Receiver","vendor_id":"0x3151","product_id":"0x3020"}]}]}"#;
    let found = parse_android_usb(json);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].name.as_str(), found[0].mode.as_str(), found[0].serial.as_str()),
        ("Samsung device", "USB only", "****1234"));
}
