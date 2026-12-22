use cantrip_api::*;
use cantrip_mechanics::statics::{creatures_with_flying, plus_pt};
use cantrip_oracle as oracle;

/// "Creatures with flying get -2/-0." A static ability (CR 604.1) that changes power in layer 7c (CR 613.4c), for as long as
/// Crosswinds is on the battlefield (CR 611.3b). Creatures without flying are not affected.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, creatures_with_flying, plus_pt::<-2, 0>, "Creatures with flying get -2/-0.")],
    ..oracle::CROSSWINDS
};
