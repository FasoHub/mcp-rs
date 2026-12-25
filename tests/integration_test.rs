use fasohub_mcp::info;

#[test]
fn exposes_public_package_info() {
    let meta = info();
    assert_eq!(meta.name, "fasohub-mcp");
    assert_eq!(meta.target, "laravel-rust");
}
