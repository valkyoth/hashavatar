//! Output fingerprints for artwork approved at 46be99e. These are not
//! asset keys: they measure the actual output, not the request metadata.

use super::*;
use hashavatar::SvgOptions;
use sanitization_crypto_interop::sha2::SanitizedSha512;

const ROUTINE: &str = include_str!("routine.sha512");
pub(super) const EXPLICIT: &str = include_str!("explicit.sha512");

pub(super) struct Fingerprint(SanitizedSha512);

impl Fingerprint {
    pub(super) fn new() -> Self {
        Self(SanitizedSha512::new())
    }

    pub(super) fn record(&mut self, bytes: &[u8]) {
        self.0.update(&(bytes.len() as u64).to_le_bytes());
        self.0.update(bytes);
    }

    pub(super) fn verify(self, kind: AvatarKind, fingerprints: &str) {
        let expected = fingerprints
            .lines()
            .filter_map(|line| line.split_once("  "))
            .find_map(|(digest, name)| (name == kind.as_str()).then_some(digest));
        let digest: String = self
            .0
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            Some(digest.as_str()),
            expected,
            "{kind:?}: frozen RGBA/SVG output differs from 46be99e"
        );
    }
}

#[test]
fn approved_automatic_and_stacked_artwork() -> Result<(), AvatarError> {
    use AvatarAccessory::*;
    assert_eq!(ROUTINE.lines().count(), AvatarKind::ALL.len());
    assert_eq!(EXPLICIT.lines().count(), AvatarKind::ALL.len());
    for kind in AvatarKind::ALL {
        let mut output = Fingerprint::new();
        // Non-square, odd sizes, and automatic choices complement the
        // square explicit matrix. Also exercise the embeddable SVG form.
        for background in AvatarBackground::ALL {
            for shape in AvatarShape::ALL {
                let style = AvatarStyle::automatic(kind, background, shape);
                let id = [
                    background.catalog_id().to_le_bytes(),
                    shape.catalog_id().to_le_bytes(),
                ]
                .concat();
                let prepared = AvatarRequest::new(89, 73, 11, id, style)?.prepare()?;
                output.record(prepared.render_rgba()?.pixels());
                output.record(prepared.render_svg()?.as_bytes());
                output.record(
                    prepared
                        .render_svg_with(SvgOptions::fragment("fixture")?)?
                        .as_bytes(),
                );
            }
        }
        if kind.capabilities().has_face_anchors() {
            for expression in AvatarExpression::ALL {
                let items = match expression {
                    AvatarExpression::Cool => [Crown, Headphones, Scarf, Halo],
                    AvatarExpression::Winking | AvatarExpression::Surprised => {
                        [Hat, Eyepatch, Headphones, Bowtie]
                    }
                    AvatarExpression::Crying | AvatarExpression::Grumpy => {
                        [Horns, Glasses, Scarf, Headphones]
                    }
                    _ => [Glasses, Hat, Halo, Headphones],
                };
                let style = AvatarStyle::new(kind, AvatarBackground::Starry, AvatarShape::Circle)
                    .with_expression(expression)
                    .with_accessories(AccessoryStack::from_slice(&items)?);
                let prepared = prepare(style, 81, 127)?;
                output.record(prepared.render_rgba()?.pixels());
                output.record(prepared.render_svg()?.as_bytes());
            }
        }
        output.verify(kind, ROUTINE);
    }
    Ok(())
}
