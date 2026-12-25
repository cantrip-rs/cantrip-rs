use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The Shield is sacrificed as the cost, so its bonus has ended while the ability is still on the stack (the ruling).
    abilities: &[effects::SACRIFICE_THIS_ENCHANTMENT_TO_RETURN_A_CREATURE],
    statics: &[static_ability(Layer::PtModify, your_creatures, plus_pt::<0, 1>, "Creatures you control get +0/+1.")],
    ..oracle::ANGELIC_SHIELD
};
