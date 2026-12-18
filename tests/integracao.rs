
use ara1775::nucleo::{analyze, angle_diff, demo_json, point_of_sail, polar_speed, report_json};
use ara1775::web::{handle, PAGE};
#[test] fn angle_wraps() { assert_eq!(angle_diff(350.0, 10.0), 20.0); assert_eq!(angle_diff(185.0, 0.0), 175.0); }
#[test] fn points_of_sail() { assert_eq!(point_of_sail(45.0), "close hauled"); assert_eq!(point_of_sail(90.0), "beam reach"); assert_eq!(point_of_sail(175.0), "run"); assert_eq!(point_of_sail(20.0), "in irons"); }
#[test] fn polar_beam_is_fastest() { assert!(polar_speed(90.0, 12.0) > polar_speed(45.0, 12.0)); assert_eq!(polar_speed(20.0, 12.0), 0.0); }
#[test] fn demo_bias_favours_pin() { let r = analyze(&demo_json()); assert_eq!(r.favoured, "pin"); assert!((r.bias_deg + 6.0).abs() < 0.01); }
#[test] fn demo_legs_and_totals() { let r = analyze(&demo_json()); assert_eq!(r.legs.len(), 3); assert!((r.total_nm - 3.5).abs() < 0.01); assert!(r.total_min > 30.0 && r.total_min < 60.0); }
#[test] fn json_headline() { assert!(report_json(&demo_json()).contains("favoured")); }
#[test] fn health_and_demo_api() {
    assert!(handle("GET /api/health HTTP/1.1\r\n\r\n").2.contains("\"porta\":17750"));
    assert!(handle("POST /api/plan HTTP/1.1\r\n\r\n{\"wind_dir\":90,\"wind_kn\":10,\"line_bearing\":180,\"legs\":[{\"name\":\"beat\",\"course\":135,\"distance_nm\":1}]}").2.contains("close hauled"));
}
#[test] fn trilingual_page_and_readmes() {
    for k in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "ara1775-lang"] { assert!(PAGE.contains(k), "missing {k}"); }
    for key in ["subtitle","hint","note","calculate","result"] { assert!(PAGE.matches(&format!("\"{}\"", key)).count() >= 3, "key {key}"); }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md","README.pt-BR.md","README.es.md"] { assert!(std::path::Path::new(root).join(f).exists(), "{f}"); }
    let en = std::fs::read_to_string(format!("{root}/README.md")).unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
}
