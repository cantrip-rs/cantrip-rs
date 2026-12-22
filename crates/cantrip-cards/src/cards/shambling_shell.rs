use cantrip_api::*;
use cantrip_mechanics::{dredge::dredge, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::plus_one_counter_on_target,
        "Sacrifice this creature: Put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE])],
    // "Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this card from your graveyard to
    // your hand.)" (CR 702.52a)
    replacements: &[dredge::<3>()],
    ..oracle::SHAMBLING_SHELL
};
