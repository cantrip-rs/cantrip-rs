use cantrip_api::*;
use cantrip_mechanics::replacements::{enter_tapped, opponents_enter_tapped};
use cantrip_oracle as oracle;

/// "Creatures your opponents control enter tapped." (CR 614.1d)
pub static CARD: CardDef = CardDef {
    replacements: &[opponents_enter_tapped::<{ enter_tapped::CREATURES }>("enters tapped")],
    ..oracle::KINJALLIS_SUNWING
};
