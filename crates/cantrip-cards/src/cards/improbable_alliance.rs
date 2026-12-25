use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::YOU_DRAW_YOUR_SECOND_CARD};
use cantrip_oracle as oracle;

/// "Whenever you draw your second card each turn, create a 1/1 blue Faerie creature token with flying" (CR 121.2, 603.2, 111.1): the
/// second card its controller draws in a turn, whoever's turn it is; a third card does not trigger it.
/// "{4}{U}{R}: Draw a card, then discard a card" (CR 602.1, 121.1, 701.9): an activated ability of the enchantment.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_DRAW_YOUR_SECOND_CARD,
            tokens::create_a_faerie,
            "Whenever you draw your second card each turn, create a 1/1 blue Faerie creature token with flying.",
        ),
        ability(cost("{4}{U}{R}"), effects::draw_then_discard::<1, 1>, "{4}{U}{R}: Draw a card, then discard a card."),
    ],
    ..oracle::IMPROBABLE_ALLIANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE];
