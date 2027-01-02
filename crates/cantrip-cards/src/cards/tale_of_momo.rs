use cantrip_api::*;
use cantrip_mechanics::history::creature_left_battlefield_this_turn;
use cantrip_mechanics::library::search_zone_and_or_library_to_hand;
use cantrip_mechanics::select;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library and graveyard for an Ally creature card?",
    "Reveal it and put it into your hand, then shuffle. If you don't, you search only your graveyard and must take a card that fits",
    "Search both",
    "Graveyard only",
);

/// "This spell costs {2} less to cast if a creature left the battlefield under your control this turn." (CR 601.2f, 118.7a):
/// asked of the event history (`history::creature_left_battlefield_this_turn`).
fn less_if_your_creature_left(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if creature_left_battlefield_this_turn(q, player) { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Search your library and/or graveyard for an Ally creature card, reveal it, and put it into your hand. If you search your
/// library this way, shuffle." (CR 701.23, 701.20a): the type read through the words of the spell (CR 612.2).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let rule = select::creature_cards(select::up_to(1)).with(select::subtype_card(Subtype::Ally)).called("Ally creature card");
    search_zone_and_or_library_to_hand(g, you, item.object, &[Zone::graveyard(you)], &ASK, rule)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search),
    own_cost_changes: &[less_if_your_creature_left],
    ..oracle::TALE_OF_MOMO
};
