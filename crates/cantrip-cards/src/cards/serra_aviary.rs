use cantrip_api::*;
use cantrip_mechanics::statics::{creatures_with_flying, plus_pt};
use cantrip_oracle as oracle;

/// "Creatures with flying get +1/+1." A static ability (CR 604.1) that changes power and toughness in layer 7c (CR 613.4c), for as
/// long as Serra Aviary is on the battlefield (CR 611.3b).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, creatures_with_flying, plus_pt::<1, 1>, "Creatures with flying get +1/+1.")],
    ..oracle::SERRA_AVIARY
};
