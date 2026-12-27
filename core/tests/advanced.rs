use suite_core::advanced::factory_parts;

#[test]
fn picks_factory_images_and_rejects_unsafe_names() {
    let parts = factory_parts("x/flash-all.sh\nx/bootloader-a.img\nx/radio-a.img\nx/image-a.zip\n").unwrap();
    assert_eq!(parts[2].as_deref(), Some("x/image-a.zip"));
    assert!(factory_parts("../image-a.zip\n").is_none());
    assert!(factory_parts("x/bootloader-a.img\n").is_none());
}
