// Numeric messages only. No pointers cross the process boundary.
pub const MESSAGE: u32 = 0x8000 + 21;
pub const SAVE: u32 = 1 << 30;
pub fn pack(values: [u64; 4], reminders: [bool; 4]) -> Option<u32> {
    if !values[..3].iter().all(|v| (1..=99).contains(v)) || !(1..=12).contains(&values[3]) {
        return None;
    }
    let mut code = SAVE;
    for i in 0..4 {
        code |= (values[i] as u32) << (i * 7);
        code |= (reminders[i] as u32) << (25 + i);
    }
    Some(code)
}
pub fn unpack(code: u32) -> Option<([u64; 4], [bool; 4])> {
    let values =
        std::array::from_fn(|i| ((code >> (7 * i)) & if i == 3 { 15 } else { 127 }) as u64);
    let reminders = std::array::from_fn(|i| code & (1 << (25 + i)) != 0);
    (pack(values, reminders) == Some(code)).then_some((values, reminders))
}
pub fn status([role, style, zoom, side, seconds, mode]: [u64; 6]) -> u64 {
    role | (style << 4) | (zoom << 6) | (side << 15) | (seconds << 16) | (mode << 30)
}
pub fn decode(v: u64) -> [u64; 6] {
    [
        v & 15,
        (v >> 4) & 3,
        (v >> 6) & 511,
        (v >> 15) & 1,
        (v >> 16) & 16383,
        (v >> 30) & 7,
    ]
}
#[cfg(test)]
#[test]
fn protocol() {
    for mask in 0..16 {
        let r = std::array::from_fn(|i| mask & (1 << i) != 0);
        let d = [99, 1, 37, 12];
        assert_eq!(unpack(pack(d, r).unwrap()), Some((d, r)));
    }
    assert_eq!(unpack(0), None);
    let view = [11, 2, 300, 1, 5940, 5];
    assert_eq!(decode(status(view)), view);
}
