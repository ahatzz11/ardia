use state::downloads::{Download, DownloadList};
use state::persistence::DataDir;
use state::persistence::documents::{load_downloads, save_downloads};

const COPIES: &str = "downloads-unreadable-";

fn list_of(rows: usize, row_bytes: usize) -> DownloadList {
    let padding = "x".repeat(row_bytes);
    let mut list = DownloadList::default();
    for n in 0..rows {
        list.upsert(
            serde_json::from_value::<Download>(serde_json::json!({
                "id": format!("00000000-0000-4000-8000-{n:012}"),
                "url": format!("https://example.com/{n}?{padding}"),
                "filename": format!("photo-{n}.jpg"),
                "path": format!("/downloads/photo-{n}.jpg"),
                "state": "finished",
                "startTime": 1_700_000_000_000_u64 + n as u64,
            }))
            .unwrap(),
        );
    }
    list
}

#[test]
fn a_download_history_over_16_mib_is_read_back_and_never_copied_aside() {
    let folder = tempfile::tempdir().unwrap();
    let dir = DataDir::new(folder.path());
    let list = list_of(70, 256 * 1024);
    for _ in 0..3 {
        assert!(save_downloads(&dir, &list).unwrap().unwrap() > 16 * 1024 * 1024);
    }
    let (reloaded, refused) = load_downloads(&dir);
    assert_eq!(
        (dir.list(COPIES).len(), reloaded.len(), refused),
        (0, 70, false),
        "copies made, rows read back, rows refused"
    );
}
