use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, plus_pt};
use cantrip_mechanics::{attach::attached_object, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1 and has flying." (CR 604.1, 613.1f, 613.4c): one sentence in two layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying, "Enchanted creature gets +1/+1 and has flying."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1 and has flying.").continues(),
    ],
    ..oracle::ARCANE_FLIGHT
};
