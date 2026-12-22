use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, itself_while_attacking};
use cantrip_oracle as oracle;

/// "This creature has flying as long as it's attacking." (CR 506.4, 604.1, 613.1f): the shared predicate holds while it is among the
/// attackers, so it has flying from the declaration of attackers and loses it when removed from combat or when combat ends.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself_while_attacking, have_flying, "This creature has flying as long as it's attacking.")],
    ..oracle::KITESAIL_CORSAIR
};
