use suite_core::ipsw::read_manifest;

#[test]
fn blocks_unlisted_models() {
    let xml = r#"<?xml version="1.0"?><plist version="1.0"><dict>
      <key>ProductVersion</key><string>18.1</string><key>ProductBuildVersion</key><string>22B83</string>
      <key>SupportedProductTypes</key><array><string>iPhone14,5</string></array></dict></plist>"#;
    assert!(read_manifest(xml, "iPhone14,5").unwrap().compatible);
    assert!(!read_manifest(xml, "iPhone14,2").unwrap().compatible);
    assert!(!read_manifest(xml, "").unwrap().compatible);
    assert!(read_manifest("not a plist", "x").is_err());
}
