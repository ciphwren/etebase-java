//! A public key's fingerprint as six words, for reading aloud during out-of-band verification.

use std::sync::LazyLock;

use libsodium_rs::crypto_generichash::generichash;

/// The EFF large wordlist (<https://www.eff.org/dice>), words only, one per line, in the list's
/// order. © Electronic Frontier Foundation, licensed under CC BY 3.0 US
/// (<https://creativecommons.org/licenses/by/3.0/us/>).
const EFF_LARGE_WORDLIST: &str = include_str!("eff_large_wordlist.txt");
static WORDS: LazyLock<Vec<&str>> = LazyLock::new(|| EFF_LARGE_WORDLIST.lines().collect());
const WORDLIST_LEN: u16 = 7776;
const WORD_COUNT: usize = 6;
const BITS_PER_WORD: u32 = 13;

/// The fingerprint of a public key as six lower-case words of the EFF large wordlist.
///
/// The key is hashed as `pretty_fingerprint` does (libsodium `generichash`: BLAKE2b, 32-byte
/// digest, no key). The first 78 bits of the digest are read as six 13-bit big-endian numbers;
/// number `n` selects word `n mod 7776`.
#[uniffi::export]
pub fn fingerprint_words(content: Vec<u8>) -> Vec<String> {
    libsodium_rs::ensure_init().expect("Failed initialising libsodium");
    let digest = generichash(&content, None, 32).expect("generichash with a 32-byte digest");
    let mut first = [0u8; 16];
    first[..10].copy_from_slice(&digest[..10]);
    let bits = u128::from_be_bytes(first);
    (1..=WORD_COUNT as u32)
        .map(|i| {
            let number = ((bits >> (128 - i * BITS_PER_WORD)) & 0x1fff) as u16;
            WORDS[usize::from(number % WORDLIST_LEN)].to_owned()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words_of(base64_key: &str) -> String {
        let key = etebase::utils::from_base64(base64_key).unwrap();
        fingerprint_words(key).join(" ")
    }

    #[test]
    fn wordlist_is_the_eff_large_wordlist_in_order() {
        assert_eq!(WORDS.len(), usize::from(WORDLIST_LEN));
        assert!(WORDS.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(
            [WORDS[0], WORDS[1], WORDS[999], WORDS[4999], WORDS[7775]],
            ["abacus", "abdomen", "cherisher", "pyramid", "zoom"]
        );
        assert!(
            WORDS
                .iter()
                .all(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'))
        );
    }

    #[test]
    fn fixed_vectors() {
        // etebase-rs's PUBKEY test fixture; its pretty_fingerprint starts "45680   71497".
        assert_eq!(
            words_of("CXNdzeU6FgHz9ei64wJbKDhHc0fkoJ1p_c8zGuFeuGA"),
            "enamel pleading ouch pounce modulator deplored"
        );
        assert_eq!(
            words_of("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"),
            "overwrite handset richly demanding uncaring girdle"
        );
        // The first number is 7809, past the list's end: it wraps to word 33.
        assert_eq!(
            words_of("AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE"),
            "achiness quizzical unpainted crept immodest humming"
        );
    }
}
