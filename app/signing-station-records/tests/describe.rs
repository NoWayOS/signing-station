// SPDX-License-Identifier: MIT OR Apache-2.0
//! Records described: each kind's lines, each way of being refused, and
//! that nothing but exactly what a signature covers is ever described.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code: a failed check panics, and tests index and compute on known data"
)]

use nowayos_signature::PublicKey;
use nowayos_signing::signer::public_key;
use nowayos_update::{
    DeploymentContents, DeploymentFields, Instruction, ListedKey, Manifest, ManifestContents,
    ManifestFields, NamedSignature, Purpose, TrustListContents, Version, manifest,
};
use proptest::prelude::*;
use signing_station_records::{Kind, Refused, describe};

/// A public key made now, from a private key that is dropped at once.
fn fresh_key() -> [u8; 64] {
    use std::hash::{BuildHasher, Hasher};
    loop {
        let word = || {
            std::collections::hash_map::RandomState::new()
                .build_hasher()
                .finish()
                .to_le_bytes()
        };
        let secret: [u8; 32] = [word(), word(), word(), word()]
            .concat()
            .try_into()
            .unwrap();
        if let Some(public) = public_key(&secret) {
            return public;
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn a_manifest(development: bool) -> ManifestContents {
    ManifestContents::new(&ManifestFields {
        product: "pump-station",
        board: "rpi5b_2gb",
        version: Version {
            major: 1,
            minor: 4,
            patch: 2,
        },
        security_version: 7,
        trust_list_version: 3,
        development,
        image_len: 4_194_304,
        image_sha256: [0xab; 32],
        reference_values: &[[1; 32], [2; 32]],
    })
    .unwrap()
}

fn a_deployment(instruction: Instruction) -> DeploymentContents {
    DeploymentContents::new(&DeploymentFields {
        product: "pump-station",
        board: "rpi5b_2gb",
        nonce: [9; 32],
        cohort: 2,
        instruction,
    })
    .unwrap()
}

fn lines(bytes: &[u8]) -> Vec<(String, String)> {
    describe(bytes)
        .unwrap()
        .lines()
        .iter()
        .map(|line| (line.label().to_owned(), line.value().to_owned()))
        .collect()
}

fn pairs(lines: &[(&str, &str)]) -> Vec<(String, String)> {
    lines
        .iter()
        .map(|(label, value)| ((*label).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn a_manifest_says_what_is_released() {
    let signed = a_manifest(false).signed_bytes();
    let summary = describe(&signed).unwrap();
    assert_eq!(summary.kind(), Kind::Manifest);
    assert_eq!(summary.kind().title(), "Update manifest");
    assert_eq!(
        lines(&signed),
        pairs(&[
            ("Product", "pump-station"),
            ("Board", "rpi5b_2gb"),
            ("Version", "1.4.2"),
            ("Build", "Release"),
            ("Security version", "7"),
            ("Needs trust list", "version 3"),
            ("Image size", "4194304 bytes"),
            ("Image SHA-256", &"ab".repeat(32)),
            ("Reference values", "2"),
        ])
    );
    assert_eq!(summary.value("Version"), Some("1.4.2"));
    assert_eq!(summary.value("Colour"), None);
}

#[test]
fn a_development_build_says_so() {
    let signed = a_manifest(true).signed_bytes();
    assert_eq!(
        describe(&signed).unwrap().value("Build"),
        Some("Development: production devices refuse it")
    );
}

#[test]
fn a_deployment_record_says_what_a_device_is_to_do() {
    let install = a_deployment(Instruction::Install([0xcd; 32])).signed_bytes();
    assert_eq!(describe(&install).unwrap().kind(), Kind::Deployment);
    assert_eq!(
        lines(&install),
        pairs(&[
            ("Product", "pump-station"),
            ("Board", "rpi5b_2gb"),
            ("Cohort", "2"),
            ("Instruction", "Install the release below"),
            ("Manifest SHA-256", &"cd".repeat(32)),
            ("Answers check-in", &"09".repeat(32)),
        ])
    );
    let stay = a_deployment(Instruction::Current).signed_bytes();
    let summary = describe(&stay).unwrap();
    assert_eq!(
        summary.value("Instruction"),
        Some("Stay on the current release")
    );
    assert_eq!(summary.value("Manifest SHA-256"), None);
}

#[test]
fn a_trust_list_names_each_key_its_purpose_and_its_id() {
    let (root, image, deployment) = (fresh_key(), fresh_key(), fresh_key());
    let list = TrustListContents::new(
        5,
        false,
        9,
        &[
            ListedKey {
                purpose: Purpose::TrustList,
                key: root,
            },
            ListedKey {
                purpose: Purpose::Image,
                key: image,
            },
            ListedKey {
                purpose: Purpose::Deployment,
                key: deployment,
            },
        ],
    )
    .unwrap();
    let id = |key: &[u8; 64]| hex(&PublicKey::from_coordinates(key).unwrap().id());
    let signed = list.signed_bytes();
    assert_eq!(describe(&signed).unwrap().kind(), Kind::TrustList);
    assert_eq!(
        lines(&signed),
        pairs(&[
            ("Version", "5"),
            ("Build", "Release"),
            ("Security ceiling", "9"),
            ("Key 1", "Root key: signs the next trust list"),
            ("Key 1 ID", &id(&root)),
            ("Key 2", "Image key: signs releases"),
            ("Key 2 ID", &id(&image)),
            ("Key 3", "Deployment key: signs what devices install"),
            ("Key 3 ID", &id(&deployment)),
        ])
    );
}

#[test]
fn a_full_trust_list_fits_a_summary() {
    let purposes = [
        Purpose::TrustList,
        Purpose::TrustList,
        Purpose::Image,
        Purpose::Image,
        Purpose::Configuration,
        Purpose::Configuration,
        Purpose::Deployment,
        Purpose::Deployment,
    ];
    let keys: Vec<ListedKey> = purposes
        .into_iter()
        .map(|purpose| ListedKey {
            purpose,
            key: fresh_key(),
        })
        .collect();
    let list = TrustListContents::new(u32::MAX, true, u32::MAX, &keys).unwrap();
    let summary = describe(&list.signed_bytes()).unwrap();
    assert_eq!(summary.lines().len(), 3 + 2 * keys.len());
    assert_eq!(
        summary.value("Key 8"),
        Some("Deployment key: signs what devices install")
    );
}

#[test]
fn a_trust_list_with_a_key_off_the_curve_is_refused() {
    let list = TrustListContents::new(
        5,
        false,
        9,
        &[
            ListedKey {
                purpose: Purpose::TrustList,
                key: fresh_key(),
            },
            ListedKey {
                purpose: Purpose::Image,
                key: [7; 64],
            },
        ],
    )
    .unwrap();
    let refused = describe(&list.signed_bytes()).unwrap_err();
    assert_eq!(refused, Refused::KeyNotOnCurve { key: 2 });
    assert_eq!(
        refused.to_string(),
        "the trust list's key 2 is not a point on P-256"
    );
}

#[test]
fn what_is_not_exactly_the_signed_bytes_is_refused_with_its_reason() {
    assert!(matches!(describe(&[]), Err(Refused::NoHeader(_))));
    assert!(matches!(describe(&[1, 0, 1]), Err(Refused::NoHeader(_))));

    let signed = a_manifest(false).signed_bytes();
    // One byte short, one byte more, and the whole signed record.
    assert!(matches!(
        describe(&signed[..signed.len() - 1]),
        Err(Refused::Manifest(_))
    ));
    let mut longer = signed.to_vec();
    longer.push(0);
    assert!(matches!(describe(&longer), Err(Refused::Manifest(_))));
    let whole = Manifest::new(
        a_manifest(false),
        &NamedSignature {
            key_id: [1; 32],
            signature: [2; 64],
        },
    );
    let mut record = vec![0u8; manifest::RECORD_LEN];
    nowayos_ipc::encode(&whole, &mut record).unwrap();
    let refused = describe(&record).unwrap_err();
    assert!(matches!(refused, Refused::Manifest(_)));
    assert!(refused.to_string().starts_with("not an update manifest: "));

    // A record of a kind the station does not sign: the header says 99.
    let mut other = signed;
    other[0] = 99;
    other[1] = 0;
    let refused = describe(&other).unwrap_err();
    assert_eq!(refused, Refused::UnknownKind { kind: 99 });
    assert_eq!(
        refused.to_string(),
        "a record of kind 99, which this station does not sign"
    );

    // A field that breaks the record's own rule: an image of no bytes.
    let mut empty_image = a_manifest(false).signed_bytes();
    let at = (0..empty_image.len() - 8)
        .find(|at| empty_image[*at..*at + 8] == 4_194_304u64.to_le_bytes())
        .unwrap();
    empty_image[at..at + 8].fill(0);
    assert!(matches!(describe(&empty_image), Err(Refused::Manifest(_))));
}

proptest! {
    /// Any bytes: described or refused, never a panic; and what is
    /// described is described the same way again.
    #[test]
    fn any_bytes_are_described_or_refused(bytes in proptest::collection::vec(any::<u8>(), 0..1300)) {
        let first = describe(&bytes);
        prop_assert_eq!(describe(&bytes), first);
    }

    /// One byte of a manifest changed: refused, or described with every
    /// line still made from the changed bytes - the change shows, or it
    /// was in a place no line reads and the record's rules allow.
    #[test]
    fn a_changed_manifest_is_refused_or_described_from_the_changed_bytes(
        at in 0..manifest::SIGNED_LEN,
        to in any::<u8>(),
    ) {
        let mut signed = a_manifest(false).signed_bytes();
        signed[at] = to;
        if let Ok(summary) = describe(&signed) {
            let decoded = ManifestContents::from_signed_bytes(&signed).unwrap();
            prop_assert_eq!(decoded.signed_bytes(), signed);
            prop_assert_eq!(summary.value("Product"), Some(decoded.product()));
            prop_assert_eq!(summary.value("Board"), Some(decoded.board()));
            let version = decoded.version().to_string();
            prop_assert_eq!(summary.value("Version"), Some(version.as_str()));
            let image = hex(&decoded.image_sha256());
            prop_assert_eq!(summary.value("Image SHA-256"), Some(image.as_str()));
        }
    }
}
