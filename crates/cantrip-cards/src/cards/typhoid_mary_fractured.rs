use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Choose one at random. If you discarded a card this turn, you choose one instead." (CR 700.2, 603.3c): the mode is chosen as the ability
/// goes on the stack, and so is whether it is you who chooses.
static MODES: ModalDef = modes(&[
    mode(tokens::create_a_treasure, "Mary \u{2014} Create a Treasure token."),
    mode(|g, item| effects::draw(g, item, 1), "Typhoid Mary \u{2014} Draw a card."),
    mode(effects::each_opponent_loses_life_you_gain_life::<2>, "Bloody Mary \u{2014} Each opponent loses 2 life and you gain 2 life."),
])
.chosen_at_random_unless(|q, me| history::cards_discarded_this_turn(q, me.controller) > 0);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ATTACKS,
        &MODES,
        "Whenever Typhoid Mary attacks, choose one at random. If you discarded a card this turn, you choose one instead.\n\u{2022} Mary \u{2014} Create a Treasure token.\n\u{2022} Typhoid Mary \u{2014} Draw a card.\n\u{2022} Bloody Mary \u{2014} Each opponent loses 2 life and you gain 2 life.",
    )],
    ..oracle::TYPHOID_MARY_FRACTURED
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
