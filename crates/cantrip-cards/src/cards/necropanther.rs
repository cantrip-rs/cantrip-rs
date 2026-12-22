use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{2}{W/B}{W/B}"), "Mutate {2}{W/B}{W/B}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::return_first_target_to_battlefield, "Whenever this creature mutates, return target creature card with mana value 3 or less from your graveyard to the battlefield.")
        .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::NECROPANTHER
};
