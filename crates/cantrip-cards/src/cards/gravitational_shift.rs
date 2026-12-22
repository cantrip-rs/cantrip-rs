use cantrip_api::*;
use cantrip_mechanics::statics::{creatures_with_flying, creatures_without_flying, plus_pt};
use cantrip_oracle as oracle;

/// "Creatures with flying get +2/+0." and "Creatures without flying get -2/-0." Two static abilities (CR 604.1) that change power in
/// layer 7c (CR 613.4c), for as long as Gravitational Shift is on the battlefield (CR 611.3b). Both apply to every creature, whoever
/// controls it, since neither text says "you control".
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, creatures_with_flying, plus_pt::<2, 0>, "Creatures with flying get +2/+0."),
        static_ability(Layer::PtModify, creatures_without_flying, plus_pt::<-2, 0>, "Creatures without flying get -2/-0."),
    ],
    ..oracle::GRAVITATIONAL_SHIFT
};
