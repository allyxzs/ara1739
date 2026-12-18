use ara1739::{analyze_json, grafico_svg, web::PAGINA, DEMO_JSON};
#[test] fn demo_stats() {
    let r = analyze_json(DEMO_JSON).unwrap();
    assert_eq!(r.m1, "67%"); assert!(r.m2.contains("pendulum") || r.m2.contains("backhand"), "{}", r.m2);
    assert_eq!(r.rows.len(), 7); assert!(!r.warnings.is_empty());
}
#[test] fn validation() {
    assert!(analyze_json("{\"serves\":[]}").is_err());
    assert!(analyze_json("not json").is_err());
    assert!(analyze_json("{\"serves\":[{\"serve\":\"x\"}]}").is_err());
}
#[test] fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().contains("#facc15"));
}
#[test] fn page_trilingual() {
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1739-lang"] {
        assert!(PAGINA.contains(s), "{s}"); }
    for k in ["\"tagline\"", "\"runDemo\"", "\"analyze\"", "\"m1\"", "\"limits\""] {
        assert_eq!(PAGINA.matches(&format!("{k}:")).count(), 3, "{k}"); }
}
#[test] fn readmes_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for l in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(t.contains(l), "{f} {l}"); } }
}
#[test] fn json_roundtrip_numbers() {
    let v = ara1739::json::parse("{\"a\":[1,2.5,true,null,\"x\"]}").unwrap();
    assert_eq!(v.get("a").unwrap().as_arr().unwrap().len(), 5);
}
