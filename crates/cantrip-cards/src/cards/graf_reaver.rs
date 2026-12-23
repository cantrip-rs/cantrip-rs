use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::destroy_first_target,
            "When this creature exploits a creature, destroy target planeswalker.",
        )
        .targets(&[targets::PLANESWALKER]),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::source_deals_one_to_controller,
            "At the beginning of your upkeep, this creature deals 1 damage to you.",
        ),
    ],
    ..oracle::GRAF_REAVER
};
