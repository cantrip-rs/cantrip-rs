use cantrip_api::*;
use cantrip_mechanics::library::search_zone_and_or_library_onto_battlefield;
use cantrip_mechanics::select::{self, up_to, Selection};
use cantrip_mechanics::{creature_cards_in_graveyard, effects, triggers};
use cantrip_oracle as oracle;

const SEARCH: Question = Question::new(
    "SearchLibrary",
    "search your graveyard, hand, and library for a card named God-Pharaoh's Gift?",
    "God-Pharaoh's Gift, found in any of them, goes onto the battlefield, and you shuffle. If you don't, you may still take it from your graveyard or hand",
    "Search all three",
    "Graveyard and hand only",
);

/// "Whenever a nontoken creature you control dies, you gain 1 life. Then you may draw a card. If you do, discard a card" (CR
/// 603.10a, 608.2c, 118.12).
fn gain_one_life_then_may_loot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    g.end_sentence();
    effects::may_draw_then_discard(g, item)
}

/// "Search your graveyard, hand, and/or library for a card named God-Pharaoh's Gift and put it onto the battlefield. If you
/// search your library this way, shuffle" (CR 701.23, 701.24): the cost has already sacrificed this artifact.
fn search_for_the_gift(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let gift = g.card_id(&super::god_pharaohs_gift::CARD);
    let rule = Selection::new(up_to(1)).with(select::named(gift));
    search_zone_and_or_library_onto_battlefield(g, you, item.object, &[Zone::graveyard(you), Zone::hand(you)], &SEARCH, rule)
}

/// "Activate only if there are six or more creature cards in your graveyard" (CR 602.5b).
fn six_or_more_creature_cards_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    creature_cards_in_graveyard(q, asker.controller) >= 6
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
            gain_one_life_then_may_loot,
            "Whenever a nontoken creature you control dies, you gain 1 life. Then you may draw a card. If you do, discard a card.",
        ),
        ability(
            cost("{2}, {T}").and(SACRIFICE_THIS),
            search_for_the_gift,
            "{2}, {T}, Sacrifice this artifact: Search your graveyard, hand, and/or library for a card named God-Pharaoh's Gift and put it onto the battlefield. If you search your library this way, shuffle. Activate only if there are six or more creature cards in your graveyard.",
        )
        .condition(six_or_more_creature_cards_in_your_graveyard),
    ],
    ..oracle::GATE_TO_THE_AFTERLIFE
};
