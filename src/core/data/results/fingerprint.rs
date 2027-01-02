/// FNV-1a over compact model JSON. Detects accidental result mix-ups.
pub(crate) fn model_fingerprint(json: &[u8]) -> u64 {
    json.iter().fold(0xcbf29ce484222325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}
