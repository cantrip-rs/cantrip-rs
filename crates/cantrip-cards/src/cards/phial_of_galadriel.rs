use cantrip_api::*;
use cantrip_mechanics::replacements::{DRAW_TWO_INSTEAD, GAIN_TWICE_THAT_MUCH_LIFE};
use cantrip_mechanics::you_have_no_cards_in_hand;
use cantrip_oracle as oracle;

/// "If you would draw a card while you have no cards in hand" (CR 121.2, 614.1a): judged as each card is about to be drawn, so the
/// second card of a two-card draw meets a hand with a card in it (the ruling), and another Phial's first resulting draw an empty one.
fn draw_with_an_empty_hand(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    (DRAW_TWO_INSTEAD.applies)(q, asker, proposal) && you_have_no_cards_in_hand(q, asker)
}

/// "If you would gain life while you have 5 or less life" (CR 119.3, 614.1a): the life total as the gain is about to happen; a
/// life total set higher is a gain of the difference (CR 119.5).
fn gain_at_5_or_less_life(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    (GAIN_TWICE_THAT_MUCH_LIFE.applies)(q, asker, proposal) && q.state().player(asker.controller).life <= 5
}

pub static CARD: CardDef = CardDef {
    replacements: &[
        ReplacementDef { applies: draw_with_an_empty_hand, hint: "draws two cards instead with an empty hand", ..DRAW_TWO_INSTEAD },
        ReplacementDef { applies: gain_at_5_or_less_life, hint: "you gain twice that much life at 5 or less", ..GAIN_TWICE_THAT_MUCH_LIFE },
    ],
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    ..oracle::PHIAL_OF_GALADRIEL
};
