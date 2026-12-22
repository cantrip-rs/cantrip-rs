use cantrip_api::*;
use cantrip_mechanics::{effects, persist, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, discard a card" (CR 601.2b, 118.8): exactly one, paid with the other costs.
    additional_cost: Some(discard_cards(1)),
    abilities: &[
        // "{4}: This creature deals 1 damage to target creature." (CR 602.2, 120.3)
        ability(Cost::mana(mana("{4}")), effects::damage_first_target::<1>, "{4}: This creature deals 1 damage to target creature.").targets(&[targets::CREATURE]),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::LESSER_MASTICORE
};
