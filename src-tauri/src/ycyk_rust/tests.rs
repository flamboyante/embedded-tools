use super::*;

#[test]
fn crc16_ccitt_false_matches_known_vector() {
    let crc = Ycyk422Work::crc16_ccitt_false(b"123456789");
    assert_eq!(crc, 0x29B1);
}

#[test]
fn reverse_accumulate_sum_is_inverted() {
    let work = Ycyk422Work::new();
    let data = [0xEB, 0x90, 0x01, 0x02];
    let sum = work.reverse_accumulate(&data);
    assert_eq!(sum, 0xFFFC);
}

#[test]
fn reverse_accumulate_error_xor_is_inverted() {
    let work = Ycyk422Work::new();
    let data = [0xEB, 0x90, 0x0F, 0x0F];
    let sum = work.reverse_accumulate_error(&data);
    assert_eq!(sum, !0x0000u16);
}

#[test]
fn check_apid_sets_bits_from_flash() {
    let mut work = Ycyk422Work::new();
    work.flash = 0xFA;
    let mut frame = [0xEB, 0x90, 0x00, 0x00];
    work.check_apid(&mut frame).expect("check_apid");
    assert_eq!(frame[2] & 0x0F, 0x01);
    assert_eq!(frame[3] & 0xF0, 0xD0);
}

#[test]
fn get_frame_segment_single_segment() {
    let mut work = Ycyk422Work::new();
    work.get_frame_segment(1).expect("segment calc");
    assert_eq!(work.segments, 1);
    assert_eq!(work.segments_end, 1);
    assert_eq!(work.segments_end_frames, 1);
    assert_eq!(work.if_file_divide, 0);
    assert_eq!(work.file_seg_length, 1);
}

#[test]
fn send_begin_builds_expected_length() -> YcykResult<()> {
    let mut work = Ycyk422Work::new();
    let temp_path = std::env::temp_dir().join("ycyk422_test.bin");
    std::fs::write(&temp_path, b"abc")?;

    let frame = work.send_begin(&temp_path, 0xFA, 0x01)?;
    assert_eq!(frame.len(), 27);

    std::fs::remove_file(temp_path)?;
    Ok(())
}

#[test]
fn send_datas_appends_checksum() -> YcykResult<()> {
    let mut work = Ycyk422Work::new();
    let payload = [0xAA, 0xBB, 0xCC];
    let frame = work.send_datas(0x1234, 1, &payload)?;
    let checksum = work.reverse_accumulate(&frame[..frame.len() - 2]);
    let tail = &frame[frame.len() - 2..];
    assert_eq!(tail, checksum.to_be_bytes());
    Ok(())
}
