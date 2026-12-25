use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this enchantment enters, draw a card, then discard a card" (CR 603.6a, 121.1, 701.9): the draw ends the sentence, and
        // the draw is a card drawn, so the second ability below triggers on it as well.
        triggered(
            triggers::THIS_ENTERS,
            effects::draw_then_discard::<1, 1>,
            "When this enchantment enters, draw a card, then discard a card.",
        ),
        // "Whenever you draw a card, target opponent mills two cards" (CR 603.2, 701.17a): one trigger for each card drawn.
        triggered(
            triggers::YOU_DRAW_A_CARD,
            effects::target_player_mills::<2>,
            "Whenever you draw a card, target opponent mills two cards.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::TEFERIS_TUTELAGE
};
