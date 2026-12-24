use cantrip_api::*;
use cantrip_mechanics::{effects, history::an_opponent_lost_life, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The condition is an intervening "if" (CR 603.4): it is checked as this creature enters and again as the trigger resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::add_mana_of_kind::<{ Mana::R as u8 }, 3>, "When this creature enters, if an opponent lost life this turn, add {R}{R}{R}.")
            .produces_mana()
            .condition(an_opponent_lost_life),
        ability(cost("{2}{R}").and(discard_cards(1)), |g, item| effects::draw(g, item, 1), "{2}{R}, Discard a card: Draw a card."),
    ],
    ..oracle::FAMISHED_FORAGERS
};
