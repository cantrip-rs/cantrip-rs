use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards_at_random::<1>),
    abilities: &[
        triggers::cycling(mana("{5}{U}{B}{R}"), "Cycling {5}{U}{B}{R} ({5}{U}{B}{R}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::target_player_discards_at_random::<2>,
            "When you cycle this card, target player discards two cards at random.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::RESOUNDING_SCREAM
};
