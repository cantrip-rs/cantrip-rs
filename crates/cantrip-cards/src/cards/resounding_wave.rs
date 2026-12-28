use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// The spell takes one target permanent and the cycling trigger two different ones (CR 115.3); each still legal as it resolves goes
/// to its owner's hand (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effects::return_each_target_to_hand),
    abilities: &[
        triggers::cycling(mana("{5}{W}{U}{B}"), "Cycling {5}{W}{U}{B} ({5}{W}{U}{B}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::return_each_target_to_hand,
            "When you cycle this card, return two target permanents to their owners' hands.",
        )
        .targets(&[targets::PERMANENT.between(2, 2)]),
    ],
    ..oracle::RESOUNDING_WAVE
};
