use cantrip_api::*;
use cantrip_mechanics::{effects, history::an_opponent_lost_life, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The first ability is no mana ability (CR 605.1b: no mana ability triggers it), so it uses the stack; the mana it adds empties at
/// the end of the phase (CR 500.5).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::add_one_each_of_two_kinds::<{ Mana::B as u8 }, { Mana::R as u8 }>, "When this creature enters, if an opponent lost life this turn, add {B}{R}.").produces_mana()
            .condition(an_opponent_lost_life),
        ability(cost("{1}{R}").and(discard_cards(1)), |g, item| effects::draw(g, item, 1), "{1}{R}, Discard a card: Draw a card."),
    ],
    ..oracle::FLAMECACHE_GECKO
};
