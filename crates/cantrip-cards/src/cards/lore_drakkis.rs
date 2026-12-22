use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{U/R}{U/R}"), "Mutate {U/R}{U/R}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::return_first_target_to_hand, "Whenever this creature mutates, return target instant or sorcery card from your graveyard to your hand.")
        .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    ..oracle::LORE_DRAKKIS
};
