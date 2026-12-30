use cantrip_api::*;
use cantrip_mechanics::replacements::{enter_tapped, opponents_enter_tapped};
use cantrip_mechanics::statics::{have_haste, your_creatures};
use cantrip_oracle as oracle;

/// "Creatures you control have haste." (CR 702.10, layer 6, CR 613.1f) and "Creatures your opponents control enter tapped."
/// (CR 614.1d: a replacement on each creature entering under an opponent's control, the same as Authority of the Consuls).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creatures, have_haste, "Creatures you control have haste.")],
    replacements: &[opponents_enter_tapped::<{ enter_tapped::CREATURES }>("Creatures your opponents control enter tapped.")],
    ..oracle::URABRASK_THE_HIDDEN
};
