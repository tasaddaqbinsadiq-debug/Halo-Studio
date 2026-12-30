use super::*;
#[test]
fn setup_round_trip() {
    for i in 0..4 {
        let mut s = Settings::default();
        s.preset(i);
        s.pins = vec![r"C:\Apps\Code editor.exe".into()];
        s.playlist = vec!["video 1.mp4".into(), "video 2.mp4".into()];
        s.set(Opt::Corner, 2);
        s.set(Opt::Peek, 1);
        s.accent = 12;
        s.custom = 0x9ae45c;
        s.song = "artist title".into();
        s.lyrics = "路.lrc".into();
        s.offset = 300;
        s.remember();
        assert_eq!(Settings::decode(&s.encode()).unwrap(), s);
    }
}
#[test]
fn old_preferences() {
    let s = Settings::decode("1 1 0 1 1 1 0 1 1 1 -200\nfilm.mp4\nl.lrc\nTest\n").unwrap();
    assert!(s.video && s.acrylic);
    assert_eq!(s.get(Opt::Material), 1);
    assert_eq!(s.offset, -200);
    assert_eq!(s.playlist, vec!["film.mp4"]);
    assert!(!s.yes(Opt::HideBar));
}
#[test]
fn bad_options() {
    let s = Options::decode("Size=404 Face=7 Widget=99 Future=0 Color=-1");
    assert_eq!(s.0[Opt::Size as usize], 2);
    assert_eq!(s.0[Opt::Face as usize], 3);
    assert_eq!(s.0[Opt::Widget as usize], 3);
}
#[test]
fn rotation() {
    let mut s = Settings::default();
    s.playlist = vec!["a".into(), "b".into()];
    s.video = true;
    for expected in ["a", "b", "a"] {
        s.rotation();
        assert_eq!(s.file, expected);
    }
    s.use_scene(5);
    s.rotation();
    assert_eq!(s.get(Opt::Scene), 0);
    assert!(!s.video && s.yes(Opt::Art));
}
#[test]
fn lrc_book() {
    let mut s = Settings::default();
    s.lyrics = "x.lrc".into();
    for i in 0..36 {
        s.song = i.to_string();
        s.remember()
    }
    s.offset = 200;
    s.remember();
    assert_eq!(s.book.len(), 32);
    assert_eq!(s.book[0].2, 200);
    assert_eq!(s.book[31].0, "4");
}
#[test]
fn clock() {
    assert_eq!(clock_format("00:47", true), "12:47 AM");
    assert_eq!(clock_format("12:09", true), "12:09 PM");
    assert_eq!(clock_format("21:30:24", true), "9:30:24 PM");
}
#[test]
fn video_fit() {
    assert_eq!(framing(1, 1920, 1080, 800, 600).1, (0, 75, 800, 525));
    assert_eq!(framing(0, 100, 200, 100, 100).0, [0., 0.25, 1., 0.75]);
    assert_eq!(framing(2, 100, 200, 100, 100).1, (0, 0, 100, 100))
}
#[test]
fn video_focus() {
    let mut s = Settings::default();
    s.set(Opt::DeskOnly, 1);
    let mut a = Activity::default();
    assert!(s.video_pause(a));
    a.desktop = true;
    assert!(!s.video_pause(a));
    a.saver = true;
    assert!(s.video_pause(a));
}
#[test]
fn check_blink() {
    assert!(blink(100) < 0.01);
    assert_eq!(blink(245), 1.);
    for i in 0..12000 {
        assert!((0.0..=1.0).contains(&blink(i)))
    }
}
#[test]
fn executable_paths() {
    assert!(local_exe(r"D:\Apps\My App.exe"));
    assert!(!local_exe(r"\\host\test.exe"));
    assert!(!local_exe("document.txt"));
    assert!(!local_exe("https://example.org/app.exe"));
}
