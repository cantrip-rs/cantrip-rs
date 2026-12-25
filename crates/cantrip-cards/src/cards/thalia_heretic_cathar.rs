use cantrip_api::*;
use cantrip_mechanics::replacements::{enter_tapped, opponents_enter_tapped};
use cantrip_oracle as oracle;

/// "Creatures and nonbasic lands your opponents control enter tapped." (CR 614.1d): `opponents_enter_tapped` with the
/// creatures and nonbasic-lands bits. Basic lands are not affected; the controller's own permanents are not affected.
pub static CARD: CardDef = CardDef {
    replacements: &[opponents_enter_tapped::<{ enter_tapped::CREATURES | enter_tapped::NONBASIC_LANDS }>("enters tapped")],
    ..oracle::THALIA_HERETIC_CATHAR
};
