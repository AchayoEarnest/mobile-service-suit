use suite_core::diagnose::*;

#[test]
fn parses_battery_getvar_and_storage() {
    assert_eq!(field("Current Battery Service state:\n  level: 85\n", "level"), "85");
    assert_eq!(field("unlocked: no\nFinished. Total time: 0.001s\n", "unlocked"), "no");
    let df = "Filesystem 1K-blocks Used Available Use% Mounted on\n/dev/block/dm-5 115343360 10485760 104857600 10% /data\n";
    assert_eq!(storage(df), "100.0 GB free of 110.0 GB");
    assert_eq!(storage("df: /data: Permission denied"), "");
}
