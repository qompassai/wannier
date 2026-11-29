//! Known-answer checks for the hand-rolled SHA-256 (render::sha256_hex),
//! cross-checked against the system `sha256sum` for the same inputs.
use wannier::render::sha256_hex;

#[test]
fn sha256_known_vectors() {
    // FIPS 180-4 examples; `printf '' | sha256sum` and `printf abc | sha256sum`
    // agree with these constants.
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    // 56-byte message: exercises the two-block padding boundary.
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}
