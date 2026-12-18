pub fn open_dialog() {
    let conn = x11rb::connect(None).unwrap();
    let _ = conn.0;
}
