use suite_core::sideload::*;

#[test]
fn only_exact_device_codes_match() {
    let meta = "ota-type=AB\npre-device=shiba\n";
    assert!(targets(meta, "shiba"));
    assert!(!targets(meta, "shib"));
    assert!(!targets(meta, ""));
    assert!(!targets("ota-type=AB", "shiba"));
}

#[test]
fn reads_only_sideload_devices() {
    let out = "List of devices attached\nA1 device device:husky\nB2 sideload product:shiba device:shiba\n";
    assert_eq!(sideload_devices(out), [("B2".into(), "shiba".into())]);
}
