use cantrip_api::*;
use cantrip_mechanics::extort;
use cantrip_mechanics::replacements::{enter_tapped, opponents_enter_tapped};
use cantrip_oracle as oracle;

/// Extort (CR 702.101a), and "Artifacts and creatures your opponents control enter tapped." (CR 614.1d, 614.12)
pub static CARD: CardDef = CardDef {
    abilities: &[extort::EXTORT],
    replacements: &[opponents_enter_tapped::<{ enter_tapped::CREATURES | enter_tapped::ARTIFACTS }>("your opponents' artifacts and creatures enter tapped")],
    ..oracle::BLIND_OBEDIENCE
};
