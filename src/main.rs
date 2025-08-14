// ANCHOR: imports
use hex_literal::hex;
use openvm_ecc_guest::{
    algebra::IntMod,
    // ecdsa::{verify_prehashed, VerifyingKey},
    weierstrass::WeierstrassPoint,
};
use openvm_k256::{
    // ecdsa::{self, signature::hazmat::PrehashVerifier, RecoveryId, Signature},
    Secp256k1, Secp256k1Point, Secp256k1Scalar, Secp256k1Coord
};
// use openvm_keccak256::keccak256;
use openvm_sha2::sha256;
use core::hint::black_box;
use elliptic_curve::{CurveArithmetic, Group};
use openvm_algebra_guest::Field;
// ANCHOR_END: imports

// ANCHOR: init
openvm::init!();
/* The init! macro will expand to the following
openvm_algebra_guest::moduli_macros::moduli_init! {
    "0xFFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFE FFFFFC2F",
    "0xFFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFE BAAEDCE6 AF48A03B BFD25E8C D0364141"
}

openvm_ecc_guest::sw_macros::sw_init! {
    Secp256k1Point,
}
*/
// ANCHOR_END: init

// ANCHOR: main
pub fn main() {
    // let x1 = Secp256k1Coord::from_u32(1);
    // let y1 = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
    //     "EEA7767E580D75BC6FDD7F58D2A84C2614FB22586068DB63B346C6E60AF21842"
    // ));
    // let mut pre = Secp256k1Point::from_xy_nonidentity(x1, y1).unwrap();

    // let x2 = Secp256k1Coord::from_u32(2);
    // let y2 = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
    //     "D1A847A8F879E0AEE32544DA5BA0B3BD1703A1F52867A5601FF6454DD8180499"
    // ));
    // let mut cur = Secp256k1Point::from_xy_nonidentity(x2, y2).unwrap();

    // for _ in 0..1000 {
    //     #[allow(clippy::op_ref)]
    //     let next = &pre + &cur;
    //     pre = cur;
    //     cur = next;
    // }

    // let x3 = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
    //     "BE675E31F8AC8200CBCC6B10CECCD6EB93FB07D99BB9E7C99CC9245C862D3AF2"
    // ));
    // let y3 = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
    //     "B44573B48FD3416DD256A8C0E1BAD03E88A78BF176778682589B9CB478FC1D79"
    // ));
    // let mut p3 = Secp256k1Point::from_xy(x3, y3).unwrap();
    // let scalar = Secp256k1Scalar::from_u32(12345678);
    // // for _ in 0..1000 {
    // //     p3 = p3 * scalar;
    // // }
    // let _result = msm(&[scalar; 1000], &[p3; 1000]);

    // let msg = b"example message";

    // let signature = hex!(
    //         "46c05b6368a44b8810d79859441d819b8e7cdc8bfd371e35c53196f4bcacdb5135c7facce2a97b95eacba8a586d87b7958aaf8368ab29cee481f76e871dbd9cb"
    //     );

    // let recid = RecoveryId::try_from(1u8).unwrap();

    // let prehash = keccak256(black_box(msg));

    // let recovered_key =
    //     VerifyingKey::<Secp256k1>::recover_from_prehash_noverify(&prehash, &signature, recid)
    //         .unwrap();

    // let expected_key = ecdsa::VerifyingKey::from_sec1_bytes(&hex!(
    //     "0200866db99873b09fc2fb1e3ba549b156e96d1a567e3284f5f0e859a83320cb8b"
    // ))
    // .unwrap();

    // let expected_key_uncompressed = expected_key.to_encoded_point(false);
    // let public_key_uncompressed = recovered_key.to_sec1_bytes(false);
    // assert_eq!(
    //     &public_key_uncompressed,
    //     &expected_key_uncompressed.as_bytes()
    // );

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
    let generator = <Secp256k1 as CurveArithmetic>::ProjectivePoint::generator();
    let scalar = <Secp256k1 as CurveArithmetic>::Scalar::from(12345678 as u64);
    let product = generator * scalar;

    let x1 = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
        "BE675E31F8AC8200CBCC6B10CECCD6EB93FB07D99BB9E7C99CC9245C862D3AF2"
    ));
    let y1 = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
        "B44573B48FD3416DD256A8C0E1BAD03E88A78BF176778682589B9CB478FC1D79"
    ));
    let p1 = Secp256k1Point::from_xy(x1, y1).unwrap();
    let scalar1 = Secp256k1Scalar::from_u32(12345678);

    let product1 = p1 * scalar1;

    let x2 = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
        "3BFFFFFF32333333333333333333333333333333333333333333333333333333"
    ));
    let y2 = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
        "AC54ECC4254A4EDCAB10CC557A9811ED1EF7CB8AFDC64820C6803D2C5F481639"
    ));
    let p2 = Secp256k1Point::from_xy(x2, y2).unwrap();
    let scalar2 = Secp256k1Scalar::from_u32(87654321);
    let product2 = p2 * scalar2;

    let p4 = product1 + product2;
    let p5 = product + p4;
    let _p6 = p4 + p5;

    // mock hash_to_curve
    let hash_input =  vec![4u8; 256];
    let _merkle_root = sha256(&black_box(hash_input));

    let mut x = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
        "BE675E31F8AC8200CBCC6B10CECCD6EB93FB07D99BB9E7C99CC9245C862D3AF2"
    ));
    for _ in 0..45 {
        x += x;
    }

    let mut y = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
        "AC54ECC4254A4EDCAB10CC557A9811ED1EF7CB8AFDC64820C6803D2C5F481639"
    ));
    for _ in 0..80 {
        y *= y;
    }

    let mut z = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
        "3BFFFFFF32333333333333333333333333333333333333333333333333333333"
    ));
    for _ in 0..15 {
        z = z.square();
    }

    let m = Secp256k1Coord::from_le_bytes_unchecked(&hex!(
        "AC54ECC4254A4EDCAB10CC557A9811ED1EF7CB8AFDC64820C6803D2C5F481639"
    ));
    for _ in 0..6 {
        m.invert();
    }

}
// ANCHOR_END: main
