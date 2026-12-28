use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{effects, named_card_search};
use cantrip_oracle as oracle;

/// "Creatures you control have base power and toughness 3/3 until end of turn. You may search your library and/or graveyard for a card named
/// Oko, the Trickster, reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 613.4b, 611.2, 701.23,
/// 701.24): the base P/T is set in layer 7b for the turn; the shared may search follows.
fn hospitality(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_have_base_pt(g, item, 3);
    let (may, ask, rule) = named_card_search!("Oko, the Trickster");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], hospitality), ..oracle::OKOS_HOSPITALITY };
