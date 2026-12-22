use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{2}{B/G}{B/G}"), "Mutate {2}{B/G}{B/G}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::return_first_target_to_hand, "Whenever this creature mutates, return target permanent card from your graveyard to your hand.")
        .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::BONEYARD_LURKER
};
