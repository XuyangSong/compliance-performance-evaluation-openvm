// ANCHOR: imports
use hex_literal::hex;
use openvm_ecc_guest::{
    algebra::IntMod,
    weierstrass::WeierstrassPoint,
    msm,
};
use openvm_ecc_guest::k256::{
    Secp256k1Point, Secp256k1Scalar, Secp256k1Coord
};
// use openvm_keccak256::keccak256;
use openvm_sha256_guest::sha256;
use core::hint::black_box;
use openvm_algebra_guest::Field;

openvm_algebra_guest::moduli_macros::moduli_init! {
    "0xFFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFE FFFFFC2F",
    "0xFFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFE BAAEDCE6 AF48A03B BFD25E8C D0364141"
}

openvm_ecc_guest::sw_macros::sw_init! {
    Secp256k1Point,
}

// ANCHOR: main
pub fn main() {
    setup_all_moduli();
    setup_all_curves();

    // mock commitments
    let commitment_input = vec![0u8; 256];
    for _ in 0..2 {
        let _commitment = sha256(&black_box(commitment_input.clone()));
    }

    // mock nullifier
    let nf_input = vec![1u8; 128];
    let _nullifier = sha256(&black_box(nf_input));

    // mock merkle root
    for _ in 0..32 {
        let merkle_root_input = vec![3u8; 64];
        let _merkle_root = sha256(&black_box(merkle_root_input));
    }

    // mock delta
    let x0 = Secp256k1Coord::from_le_bytes(&hex!(
        "BE675E31F8AC8200CBCC6B10CECCD6EB93FB07D99BB9E7C99CC9245C862D3AF2"
    ));
    let y0 = Secp256k1Coord::from_le_bytes(&hex!(
        "B44573B48FD3416DD256A8C0E1BAD03E88A78BF176778682589B9CB478FC1D79"
    ));
    let p0 = Secp256k1Point::from_xy(x0, y0).unwrap();
    let scalar0 = Secp256k1Scalar::from_u32(12345678);

    let product0 = msm(&[scalar0], &[p0]);

    let x1 = Secp256k1Coord::from_le_bytes(&hex!(
        "BE675E31F8AC8200CBCC6B10CECCD6EB93FB07D99BB9E7C99CC9245C862D3AF2"
    ));
    let y1 = Secp256k1Coord::from_le_bytes(&hex!(
        "B44573B48FD3416DD256A8C0E1BAD03E88A78BF176778682589B9CB478FC1D79"
    ));
    let p1 = Secp256k1Point::from_xy(x1, y1).unwrap();
    let scalar1 = Secp256k1Scalar::from_u32(12345678);

    // let product1 = &p1 * &scalar1;
    let product1 = msm(&[scalar1], &[p1]);

    let x2 = Secp256k1Coord::from_le_bytes(&hex!(
        "3BFFFFFF32333333333333333333333333333333333333333333333333333333"
    ));
    let y2 = Secp256k1Coord::from_le_bytes(&hex!(
        "AC54ECC4254A4EDCAB10CC557A9811ED1EF7CB8AFDC64820C6803D2C5F481639"
    ));
    let p2 = Secp256k1Point::from_xy(x2, y2).unwrap();
    let scalar2 = Secp256k1Scalar::from_u32(87654321);
    // let product2 = p2 * scalar2;
    let product2 = msm(&[scalar2], &[p2]);

    let p4 = product1 + product2;
    let p5 = &product0 + &p4;
    let _p6 = p4 + p5;

    // mock hash_to_curve
    let hash_input =  vec![4u8; 256];
    let _merkle_root = sha256(&black_box(hash_input));

    let mut x = Secp256k1Coord::from_le_bytes(&hex!(
        "BE675E31F8AC8200CBCC6B10CECCD6EB93FB07D99BB9E7C99CC9245C862D3AF2"
    ));
    for _ in 0..45 {
        x += x.clone();
    }

    let mut y = Secp256k1Coord::from_le_bytes(&hex!(
        "AC54ECC4254A4EDCAB10CC557A9811ED1EF7CB8AFDC64820C6803D2C5F481639"
    ));
    for _ in 0..80 {
        y *= y.clone();
    }

    let mut z = Secp256k1Coord::from_le_bytes(&hex!(
        "3BFFFFFF32333333333333333333333333333333333333333333333333333333"
    ));
    for _ in 0..15 {
        z = z.square();
    }

    let m = Secp256k1Coord::from_le_bytes(&hex!(
        "AC54ECC4254A4EDCAB10CC557A9811ED1EF7CB8AFDC64820C6803D2C5F481639"
    ));
    for _ in 0..6 {
        m.invert();
    }

}
// ANCHOR_END: main
