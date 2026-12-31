use cantrip_api::*;
use cantrip_mechanics::{effects, library, replacements, select, triggers};
use cantrip_oracle as oracle;

static ASK: Question = Question::new(
    "Ascend",
    "search your library for a card instead of drawing a card?",
    "The card is put into your hand, then you shuffle. If you don't, the draw goes on as it was.",
    "Search",
    "Draw",
);

/// "If you drew two or more cards this turn" (CR 603.4): asked as the end step begins and as the ability resolves.
fn you_drew_two_or_more_cards_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().drawn(asker.controller) >= 2
}

/// "As long as this enchantment has six or more quest counters on it, if you would draw a card" (CR 121.6, 614.1a): each card of several.
fn you_would_draw_with_six_quest_counters_here(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::you_would_draw_a_card(q, asker, proposal) && q.obj(asker.source).counters(CounterKind::Quest) >= 6
}

/// "Search your library for a card, put that card into your hand, then shuffle" (CR 701.23): the card is not drawn (CR 121.5).
fn search_for_a_card(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let _ = library::find_to_hand(g, asker.controller, asker.source, select::CARD, false);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
        "At the beginning of each end step, if you drew two or more cards this turn, you may put a quest counter on this enchantment.",
    )
    .condition(you_drew_two_or_more_cards_this_turn)],
    replacements: &[replacement(
        ReplacementKind::Draw,
        you_would_draw_with_six_quest_counters_here,
        replacements::instead_of_drawing,
        "As long as this enchantment has six or more quest counters on it, if you would draw a card, you may instead search your library for a card, put that card into your hand, then shuffle.",
    )
    .then(search_for_a_card)
    .optional(&ASK)],
    ..oracle::ARCHMAGE_ASCENSION
};
