use runbox::vfs::{ChangeKind, Vfs};

#[test]
fn invalid_destinations_preserve_tree_and_accounting() {
    let mut fs = Vfs::new();
    fs.write("/a", vec![1]).unwrap();
    fs.write("/dir/child", vec![2]).unwrap();
    fs.drain_changes();
    let before = fs.snapshot();
    let stats = serde_json::to_value(fs.stats()).unwrap();
    for path in ["", "/", "///", "/a/b", "/dir"] {
        assert!(fs.write(path, vec![3]).is_err());
        assert_eq!(fs.snapshot(), before);
        assert_eq!(serde_json::to_value(fs.stats()).unwrap(), stats);
        assert!(fs.peek_changes().is_empty());
    }
    assert!(fs.remove("/").is_err());
    assert!(fs.mkdir("/a").is_err());
    assert_eq!(fs.read("/a").unwrap(), [1]);
    assert_eq!(fs.read("/dir/child").unwrap(), [2]);
    assert_eq!(fs.list("/").unwrap(), ["a", "dir"]);
}

#[test]
fn chunks_clamp_without_overflow() {
    let mut fs = Vfs::new();
    fs.write("/a", b"abc".to_vec()).unwrap();
    assert_eq!(fs.read_chunk("/a", 1, usize::MAX).unwrap(), b"bc");
    assert!(fs.read_chunk("/a", 1, 0).unwrap().is_empty());
    assert!(fs.read_chunk("/a", 3, 1).unwrap().is_empty());
}

#[test]
fn aliases_and_lazy_files_share_metadata() {
    let mut fs = Vfs::new();
    fs.register_lazy("//src//a", 12, 1, 10);
    fs.register_lazy("src/a", 5, 2, 20);
    assert!(fs.is_lazy("/src/a"));
    assert_eq!(fs.stats().file_count, 1);
    assert_eq!(fs.stats().total_size, 5);
    assert!(fs.fulfill_lazy("/unknown", vec![]).is_err());
    fs.fulfill_lazy("src/a", vec![255, 255]).unwrap();
    assert_eq!(fs.stats().binary_count, 1);
    assert_eq!(fs.stats().total_size, 2);
    assert_eq!(fs.file_size("//src//a"), Some(2));
    fs.write("src/a", vec![0]).unwrap();
    assert_eq!(fs.stats().binary_count, 0);
    assert_eq!(fs.dir_size("src"), 1);
    assert_eq!(fs.snapshot().len(), 1);
    fs.remove("//src/").unwrap();
    assert_eq!(fs.stats().file_count, 0);
    assert!(fs.snapshot().is_empty());
}

#[test]
fn compression_preserves_logical_size_and_plain_marker() {
    let mut fs = Vfs::new();
    let plain = b"CMP\x01plain".to_vec();
    fs.write("/keep", plain.clone()).unwrap();
    assert_eq!(fs.read_maybe_compressed("/keep").unwrap(), plain);
    fs.write("/data", vec![0]).unwrap();
    fs.drain_changes();
    fs.write_compressed("data", vec![255; 4096]).unwrap();
    assert_eq!(fs.stats().total_size, 4096 + plain.len());
    assert_eq!(fs.stats().binary_count, 1);
    assert_eq!(fs.read_maybe_compressed("//data").unwrap(), vec![255; 4096]);
    assert_eq!(fs.drain_changes()[0].kind, ChangeKind::Modified);
    fs.write("/data", plain.clone()).unwrap();
    assert_eq!(fs.read_maybe_compressed("/data").unwrap(), plain);
    fs.remove("data").unwrap();
    assert_eq!(fs.stats().total_size, plain.len());
    fs.drain_changes();
    fs.write_compressed(".git/HEAD", vec![0; 4096]).unwrap();
    assert!(fs.peek_changes().is_empty());
}

#[test]
fn diff_detects_deletion_even_when_count_is_unchanged() {
    let mut fs = Vfs::new();
    fs.write("/remove", vec![0]).unwrap();
    fs.write("/edit", vec![1]).unwrap();
    let previous = fs.snapshot();
    fs.write("/edit", vec![2]).unwrap();
    assert_eq!(fs.diff_snapshot(&previous).total_changes(), 1);
    fs.write("/new", vec![3]).unwrap();
    fs.remove("/remove").unwrap();
    let diff = fs.diff_snapshot(&previous);
    assert_eq!(diff.deleted, ["/remove"]);
    assert_eq!(diff.added, ["/new"]);
    assert_eq!(diff.modified, ["/edit"]);
}
#[test]
fn bounded_queues_keep_newest_items_in_order() {
    use runbox::{
        terminal::Terminal,
        websocket::{WsChannel, WsMessage},
    };
    let mut channel = WsChannel::new();
    let mut terminal = Terminal::default();
    for i in 0..2005 {
        terminal.add_history(i.to_string());
        channel.broadcast_vfs_change(&i.to_string(), "modified", None);
    }
    let cmds = terminal.get_history();
    let messages = channel.drain_pending();
    assert_eq!(cmds.len(), 1000);
    assert_eq!(messages.len(), 1000);
    for (i, msg) in messages.iter().enumerate() {
        let WsMessage::VfsChange { path, .. } = msg else {
            panic!("expected file change")
        };
        assert_eq!(path, &(1005 + i).to_string());
        assert_eq!(path, &cmds[i]);
    }
    assert!(channel.drain_pending().is_empty());
}

#[test]
fn preview_history_retains_ten_stopped_sessions() {
    use runbox::preview::{PreviewConfig, PreviewManager, PreviewStatus};
    let mut manager = PreviewManager::new();
    for i in 0..15 {
        manager.start(PreviewConfig::default(), i);
    }
    assert_eq!(manager.history().len(), 10);
    for (time, session) in (4..14).zip(manager.history()) {
        assert_eq!(session.started_at, Some(time));
        assert_eq!(session.status, PreviewStatus::Stopped);
    }
    assert!(manager.is_running());
}

#[test]
fn reload_history_is_bounded() {
    use runbox::hotreload::HotReloader;
    let mut fs = Vfs::new();
    let mut reloader = HotReloader::new(0);
    for i in 0..150 {
        fs.write("/a.js", vec![i]).unwrap();
        assert!(reloader.feed(fs.drain_changes(), u64::from(i)).is_some());
    }
    assert_eq!(reloader.reload_count(), 100);
}
