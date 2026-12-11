use rc_zip::{
    encoding::Encoding,
    fsm::{ArchiveFsm, FsmResult},
    Archive,
};

fn read(name: &str) -> Archive {
    let path = format!("{}/../testdata/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(path).unwrap();
    let mut fsm = ArchiveFsm::new(bytes.len() as u64);
    loop {
        if let Some(offset) = fsm.wants_read() {
            let rest = &bytes[offset as usize..];
            let len = rest.len().min(fsm.space().len());
            fsm.space()[..len].copy_from_slice(&rest[..len]);
            fsm.fill(len);
        }
        fsm = match fsm.process().unwrap() {
            FsmResult::Continue(fsm) => fsm,
            FsmResult::Done(archive) => return archive,
        };
    }
}

#[test]
fn names_read_the_same_with_or_without_detection() {
    let cases = [
        ("cp-437.zip", Encoding::Cp437, "français"),
        ("utf8-7zip.zip", Encoding::Utf8, "世界"),
        ("utf8-infozip.zip", Encoding::Utf8, "世界"),
        // macOS's Archive Utility doesn't set the UTF-8 flag.
        ("utf8-osx.zip", Encoding::Utf8, "世界"),
        ("utf8-winrar.zip", Encoding::Utf8, "世界"),
        ("utf8-winzip.zip", Encoding::Utf8, "世界"),
    ];
    for (name, encoding, first) in cases {
        let archive = read(name);
        assert_eq!(archive.encoding(), encoding, "{name}");
        assert_eq!(archive.entries().next().unwrap().name, first, "{name}");
    }
}

#[cfg(feature = "encoding-detection")]
#[test]
fn shift_jis_is_detected() {
    let archive = read("shift-jis.zip");
    assert_eq!(archive.encoding(), Encoding::ShiftJis);
    assert_eq!(
        archive.entries().next().unwrap().name,
        "should-be-jis/ot_運命のワルツﾈぞなぞ小さな楽しみ遊びま.longboi"
    );
}

#[cfg(not(feature = "encoding-detection"))]
#[test]
fn shift_jis_reads_as_cp437_without_detection() {
    let archive = read("shift-jis.zip");
    assert_eq!(archive.encoding(), Encoding::Cp437);
    assert_eq!(
        archive.entries().next().unwrap().name,
        "should-be-jis/ot_ë^û╜é╠âÅâïâc╚é╝é╚é╝Å¼é│é╚èyé╡é▌ùVé╤é▄.longboi"
    );
}
