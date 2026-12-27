use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

/// "Creatures you control get +0/+1" (CR 613.4c, layer 7c): the controller's creatures only, as Glorious Anthem's +1/+1 is.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::your_creatures, statics::plus_pt::<0, 1>, "Creatures you control get +0/+1.")],
    abilities: &[triggered(THIS_ENTERS, tokens::create_a_food_token, "When this enchantment enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")")],
    ..oracle::FORTIFYING_PROVISIONS
};
