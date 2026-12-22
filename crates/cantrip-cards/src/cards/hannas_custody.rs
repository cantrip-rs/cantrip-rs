use cantrip_api::*;
use cantrip_mechanics::statics::{all_artifacts, have_shroud};
use cantrip_oracle as oracle;

/// "All artifacts have shroud." Shroud is given in layer 6 (CR 613.1f) to every artifact, whoever controls it, for as long as the
/// Custody is on the battlefield (CR 611.3b).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        all_artifacts,
        have_shroud,
        "All artifacts have shroud. (They can't be the targets of spells or abilities.)",
    )],
    ..oracle::HANNAS_CUSTODY
};
