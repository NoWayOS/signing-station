// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the station is asked to sign, in plain words.
//!
//! The station signs NoWayOS's release records: an update manifest, a
//! deployment record, a trust list. Each is a fixed layout that
//! `nowayos-update` decodes, and a signature covers its header and its
//! signed fields. [`describe`] takes exactly those bytes - the bytes that
//! will be signed, nothing before a signature exists - and gives back what
//! they say, as lines for the screen ([`Summary`]), or why the station
//! will not sign them ([`Refused`]).
//!
//! **What is shown is what is signed.** A summary is made only from bytes
//! the record's own decoder accepted, and that decoder accepts only the
//! whole of what a signature covers: every byte described, and not one
//! more. Anything else is refused with its reason - bytes of another
//! length, a record of a kind the station does not sign, a field that
//! breaks one of the record's rules, a trust list naming a key that is not
//! a point on the curve.
//!
//! No heap, no panics, no `unsafe`: every input is hostile until decoded.

#![no_std]

use core::fmt::{self, Write};

use nowayos_bounded::{BoundedStr, BoundedVec};
use nowayos_ipc::{DecodeError, Header, Message};
use nowayos_signature::PublicKey;
use nowayos_update::{
    DeploymentContents, DeploymentError, Instruction, ManifestContents, ManifestError, Purpose,
    TrustListContents, TrustListError,
};

/// The most lines a summary has: a trust list's three, and two for each of
/// its eight keys.
pub const MAX_LINES: usize = 20;

/// The longest value, in bytes: a SHA-256 in hexadecimal is 64.
pub const VALUE_LEN: usize = 96;

/// The kinds of record the station signs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A release's update manifest, signed by the image key.
    Manifest,
    /// A deployment record: what a device is to install, signed by the
    /// deployment key.
    Deployment,
    /// A trust list: which keys may sign what, signed by a root key.
    TrustList,
}

impl Kind {
    /// What the screen calls it.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Manifest => "Update manifest",
            Self::Deployment => "Deployment record",
            Self::TrustList => "Trust list",
        }
    }
}

/// One thing a record says: what it is, and its value.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Line {
    label: BoundedStr<24>,
    value: BoundedStr<VALUE_LEN>,
}

impl Line {
    /// What the value is: "Product", "Version".
    #[must_use]
    pub fn label(&self) -> &str {
        self.label.as_str()
    }

    /// The value, as the screen shows it.
    #[must_use]
    pub fn value(&self) -> &str {
        self.value.as_str()
    }
}

/// What a record says, line by line, in the order the screen shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    kind: Kind,
    lines: BoundedVec<Line, MAX_LINES>,
}

impl Summary {
    /// The kind of record.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// Its lines.
    #[must_use]
    pub fn lines(&self) -> &[Line] {
        self.lines.as_slice()
    }

    /// The value of the first line with this label, if there is one.
    #[must_use]
    pub fn value(&self, label: &str) -> Option<&str> {
        self.lines
            .iter()
            .find(|line| line.label() == label)
            .map(Line::value)
    }
}

/// Why the station will not sign what it was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refused {
    /// Too short to be any record: it has no header.
    NoHeader(DecodeError),
    /// A record of a kind the station does not sign.
    UnknownKind {
        /// The kind its header gives.
        kind: u16,
    },
    /// Not what a signature over an update manifest covers.
    Manifest(ManifestError),
    /// Not what a signature over a deployment record covers.
    Deployment(DeploymentError),
    /// Not what a signature over a trust list covers.
    TrustList(TrustListError),
    /// A trust list names a key that is not a point on the curve.
    KeyNotOnCurve {
        /// Which key, counted from 1.
        key: usize,
    },
    /// More to say than a summary holds: nothing is shown in part.
    TooLong,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoHeader(error) => write!(f, "not a record: {error}"),
            Self::UnknownKind { kind } => {
                write!(
                    f,
                    "a record of kind {kind}, which this station does not sign"
                )
            }
            Self::Manifest(error) => write!(f, "not an update manifest: {error}"),
            Self::Deployment(error) => write!(f, "not a deployment record: {error}"),
            Self::TrustList(error) => write!(f, "not a trust list: {error}"),
            Self::KeyNotOnCurve { key } => {
                write!(f, "the trust list's key {key} is not a point on P-256")
            }
            Self::TooLong => f.write_str("the record says more than the screen can show whole"),
        }
    }
}

/// What `bytes` say, if they are exactly what a signature over a record the
/// station signs covers: the record's header, then its signed fields.
///
/// # Errors
///
/// The [`Refused`] saying why not: nothing of such bytes is shown as a
/// record, and nothing of them is signed.
pub fn describe(bytes: &[u8]) -> Result<Summary, Refused> {
    let header = Header::parse(bytes).map_err(Refused::NoHeader)?;
    let draft = match header.kind {
        <nowayos_update::Manifest as Message>::KIND => manifest(bytes)?,
        <nowayos_update::Deployment as Message>::KIND => deployment(bytes)?,
        <nowayos_update::TrustList as Message>::KIND => trust_list(bytes)?,
        kind => return Err(Refused::UnknownKind { kind }),
    };
    // A summary that overflowed is refused whole, never shown cut short.
    if draft.overflowed {
        return Err(Refused::TooLong);
    }
    Ok(Summary {
        kind: draft.kind,
        lines: draft.lines,
    })
}

/// A summary being written: any line or value that does not fit marks it.
struct Draft {
    kind: Kind,
    lines: BoundedVec<Line, MAX_LINES>,
    overflowed: bool,
}

impl Draft {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            lines: BoundedVec::new(),
            overflowed: false,
        }
    }

    /// Adds a line: `label`, and `value` as it formats.
    fn line(&mut self, label: fmt::Arguments<'_>, value: fmt::Arguments<'_>) {
        let mut line = Line::default();
        if line.label.write_fmt(label).is_err()
            || line.value.write_fmt(value).is_err()
            || self.lines.push(line).is_err()
        {
            self.overflowed = true;
        }
    }
}

/// Bytes in lower-case hexadecimal.
struct Hex<'a>(&'a [u8]);

impl fmt::Display for Hex<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// "Release", or what a development build is.
const fn build(development: bool) -> &'static str {
    if development {
        "Development: production devices refuse it"
    } else {
        "Release"
    }
}

fn manifest(bytes: &[u8]) -> Result<Draft, Refused> {
    let record = ManifestContents::from_signed_bytes(bytes).map_err(Refused::Manifest)?;
    let mut draft = Draft::new(Kind::Manifest);
    draft.line(
        format_args!("Product"),
        format_args!("{}", record.product()),
    );
    draft.line(format_args!("Board"), format_args!("{}", record.board()));
    draft.line(
        format_args!("Version"),
        format_args!("{}", record.version()),
    );
    draft.line(
        format_args!("Build"),
        format_args!("{}", build(record.is_development())),
    );
    draft.line(
        format_args!("Security version"),
        format_args!("{}", record.security_version()),
    );
    draft.line(
        format_args!("Needs trust list"),
        format_args!("version {}", record.trust_list_version()),
    );
    draft.line(
        format_args!("Image size"),
        format_args!("{} bytes", record.image_len()),
    );
    draft.line(
        format_args!("Image SHA-256"),
        format_args!("{}", Hex(&record.image_sha256())),
    );
    draft.line(
        format_args!("Reference values"),
        format_args!("{}", record.reference_value_count()),
    );
    Ok(draft)
}

fn deployment(bytes: &[u8]) -> Result<Draft, Refused> {
    let record = DeploymentContents::from_signed_bytes(bytes).map_err(Refused::Deployment)?;
    let mut draft = Draft::new(Kind::Deployment);
    draft.line(
        format_args!("Product"),
        format_args!("{}", record.product()),
    );
    draft.line(format_args!("Board"), format_args!("{}", record.board()));
    draft.line(format_args!("Cohort"), format_args!("{}", record.cohort()));
    match record.instruction() {
        Instruction::Current => draft.line(
            format_args!("Instruction"),
            format_args!("Stay on the current release"),
        ),
        Instruction::Install(manifest) => {
            draft.line(
                format_args!("Instruction"),
                format_args!("Install the release below"),
            );
            draft.line(
                format_args!("Manifest SHA-256"),
                format_args!("{}", Hex(&manifest)),
            );
        }
    }
    draft.line(
        format_args!("Answers check-in"),
        format_args!("{}", Hex(&record.nonce())),
    );
    Ok(draft)
}

/// What a listed key may sign, as the screen says it.
const fn purpose(purpose: Purpose) -> &'static str {
    match purpose {
        Purpose::TrustList => "Root key: signs the next trust list",
        Purpose::Image => "Image key: signs releases",
        Purpose::Configuration => "Configuration key: signs device configuration",
        Purpose::Deployment => "Deployment key: signs what devices install",
    }
}

fn trust_list(bytes: &[u8]) -> Result<Draft, Refused> {
    let record = TrustListContents::from_signed_bytes(bytes).map_err(Refused::TrustList)?;
    let mut draft = Draft::new(Kind::TrustList);
    draft.line(
        format_args!("Version"),
        format_args!("{}", record.version()),
    );
    draft.line(
        format_args!("Build"),
        format_args!("{}", build(record.is_development())),
    );
    draft.line(
        format_args!("Security ceiling"),
        format_args!("{}", record.security_ceiling()),
    );
    for (number, listed) in (1usize..).zip(record.keys()) {
        let key = PublicKey::from_coordinates(&listed.key)
            .map_err(|_| Refused::KeyNotOnCurve { key: number })?;
        draft.line(
            format_args!("Key {number}"),
            format_args!("{}", purpose(listed.purpose)),
        );
        draft.line(
            format_args!("Key {number} ID"),
            format_args!("{}", Hex(&key.id())),
        );
    }
    Ok(draft)
}
