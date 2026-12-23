//! A save applies the object limit its reader applies: what it writes opens again, and what the
//! reader would refuse is refused before it is written.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craft_pcraft_bundle::{DirectoryBundle, Error, Limits, ObjectKind, ZipBundle, ZipBundleWriter, encode_object};

const LIMIT: usize = 64 << 10;

fn limits() -> Limits {
    Limits { max_object_bytes: LIMIT as u64, max_decoded_object_bytes: LIMIT as u64, ..Limits::default() }
}

/// A bundle holding one highly compressible object of `len` bytes, and the object's path.
fn bundle(len: usize) -> (ZipBundleWriter, String) {
    let object = encode_object(ObjectKind::Blob, &vec![0; len]);
    let mut writer = ZipBundleWriter::with_limits(limits());
    writer.set_manifest(b"{}".to_vec()).unwrap();
    writer.stage_compressed_object(&object.path, object.compressed).unwrap();
    (writer, object.path)
}

#[test]
fn a_saved_object_at_the_limit_opens_and_a_larger_one_is_not_saved() {
    let root = std::env::temp_dir().join(format!("craft-bundle-limits-{}", std::process::id()));

    let (writer, path) = bundle(LIMIT);
    let zip = writer.finish().unwrap();
    assert_eq!(ZipBundle::open(&zip, limits()).unwrap().object(&path).unwrap().len(), LIMIT);
    bundle(LIMIT).0.save_directory(&root).unwrap();
    assert_eq!(DirectoryBundle::open(&root, limits()).unwrap().object(&path).unwrap().len(), LIMIT);

    // The oversized object compresses to far less than the limit, so only its decoded size counts.
    let (writer, path) = bundle(LIMIT + 1);
    assert!(matches!(writer.finish(), Err(Error::LimitExceeded { .. })));
    assert!(matches!(bundle(LIMIT + 1).0.save_directory(&root), Err(Error::LimitExceeded { .. })));
    assert!(!root.join(path).exists());

    std::fs::remove_dir_all(root).unwrap();
}
