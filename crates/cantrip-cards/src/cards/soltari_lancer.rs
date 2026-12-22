use cantrip_api::*;
use cantrip_mechanics::statics::{have_first_strike, itself_while_attacking};
use cantrip_oracle as oracle;

/// "This creature has first strike as long as it's attacking." (CR 508.1k, 604.1, 613.1f, 702.7): the shared predicate holds while it is
/// among the attackers, so it has first strike from the declaration of attackers and loses it when removed from combat or combat ends.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself_while_attacking, have_first_strike, "This creature has first strike as long as it's attacking.")],
    ..oracle::SOLTARI_LANCER
};
