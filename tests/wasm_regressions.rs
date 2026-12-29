#![cfg(target_arch = "wasm32")]
use runbox::wasm::RunboxInstance;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn invalid_writes_do_not_interrupt_the_session() {
    let mut app = RunboxInstance::new();
    assert!(app.write_file("/", b"x").is_err());
    assert!(app.remove_file("/").is_err());
    assert_eq!(app.hot_tick(0), "null");
    app.write_file("/src/app.js", b"first").unwrap();
    assert!(app.write_file("/src", b"oops").is_err());
    assert_eq!(app.read_file("src//app.js").unwrap(), b"first");
    app.hot_tick(1);
    assert_ne!(app.hot_flush(), "null");
    assert!(app.exec("echo ready").contains("ready"));
}

#[wasm_bindgen_test]
fn command_globs_expand_after_writes() {
    let mut app = RunboxInstance::new();
    app.write_file("/entry.js", b"one").unwrap();
    app.write_file("/style.css", b"two").unwrap();
    let output = app.exec("echo /*.js");
    assert!(output.contains("entry.js"), "{output}");
    assert!(!output.contains("style.css"));
}
