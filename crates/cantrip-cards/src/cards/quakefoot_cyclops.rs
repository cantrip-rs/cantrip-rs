use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to two target creatures can't block this turn" (CR 509.1b, 608.2b) as the enters trigger, and "target creature can't block
/// this turn" as the cycling trigger (CR 603.1): each target still legal when its ability resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{1}{R}"), "Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)"),
        triggered(
            triggers::THIS_ENTERS,
            effects::each_target_cant_block_this_turn,
            "When this creature enters, up to two target creatures can't block this turn.",
        )
        .targets(&[up_to(2, targets::CREATURE.filter)]),
        triggered(triggers::YOU_CYCLE_THIS_CARD, effects::first_target_cant_block_this_turn, "When you cycle this card, target creature can't block this turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::QUAKEFOOT_CYCLOPS
};
