use super::util::role_color;
use crate::{
    AvatarAccessory, AvatarAccessorySlot, AvatarAnchorSet, AvatarExpression, AvatarTraitVector,
    ResolvedStyle, paint::Color,
};

/// All subject colors and variations come from the already-resolved style.
#[derive(Clone, Copy)]
pub(super) struct Rig {
    pub(super) style: ResolvedStyle,
    pub(super) traits: AvatarTraitVector,
    pub(super) primary: Color,
    pub(super) secondary: Color,
    pub(super) accent: Color,
    pub(super) light: Color,
    pub(super) ink: Color,
}

impl Rig {
    pub(super) fn new(style: ResolvedStyle, traits: AvatarTraitVector) -> Self {
        let colors = style.color_roles();
        Self {
            style,
            traits,
            primary: role_color(colors.primary()),
            secondary: role_color(colors.secondary()),
            accent: role_color(colors.accent()),
            light: role_color(colors.light()),
            ink: role_color(colors.ink()),
        }
    }

    pub(super) fn has(self, item: AvatarAccessory) -> bool {
        self.style.accessories().iter().any(|a| a == item)
    }

    pub(super) fn headwear(self) -> bool {
        self.style
            .accessories()
            .iter()
            .any(|item| item.slot() == AvatarAccessorySlot::Headwear)
    }

    pub(super) fn native_mouth(self) -> bool {
        matches!(
            self.style.expression(),
            AvatarExpression::Default | AvatarExpression::Cool
        )
    }

    pub(super) fn shade(self) -> Color {
        self.primary.mix(self.ink, 80)
    }

    pub(super) fn tint(self) -> Color {
        self.primary.mix(self.light, 150)
    }
}

/// Short-side percentages for the symmetric, whole-unit catalog landmarks.
#[derive(Clone, Copy)]
pub(super) struct Face {
    pub(super) spacing: i32,
    pub(super) eyes: i32,
    pub(super) mouth: i32,
    pub(super) brim: i32,
    pub(super) neck: i32,
    pub(super) half: i32,
    pub(super) radius: i32,
}

impl From<AvatarAnchorSet> for Face {
    fn from(anchors: AvatarAnchorSet) -> Self {
        Self {
            spacing: 50 - i32::from(anchors.left_eye().x_basis_points()) / 100,
            eyes: i32::from(anchors.left_eye().y_basis_points()) / 100,
            mouth: i32::from(anchors.mouth().y_basis_points()) / 100,
            brim: i32::from(anchors.crown().y_basis_points()) / 100,
            neck: i32::from(anchors.neck().y_basis_points()) / 100,
            half: i32::from(anchors.face_width_basis_points()) / 200,
            radius: i32::from(anchors.eye_radius_basis_points()) / 100,
        }
    }
}

impl Face {
    pub(super) fn eye_x(self, side: i32) -> i32 {
        50 + side * self.spacing
    }

    pub(super) fn lens(self) -> i32 {
        (self.radius + 4).min(self.spacing - 2)
    }
}
