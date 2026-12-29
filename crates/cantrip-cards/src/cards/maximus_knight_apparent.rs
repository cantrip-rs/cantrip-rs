use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("SearchLibrary", "search your library for an Equipment card with mana value 2?", "Reveal it and put it into your hand, then shuffle", "Search", "Don't search");

/// "You may search your library for an Equipment card with mana value 2, reveal it, put it into your hand, then shuffle." (CR 701.23,
/// 202.3, 205.3g): the subtype is read through the words of this card's text (CR 612.2).
fn may_search_for_a_two_mana_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let equipment = g.words(item.object).subtype(Subtype::Equipment);
    let rule = select::cards(select::up_to(1)).with(select::subtype_card(equipment)).with(select::mana_value_exactly(2)).called("Equipment with mana value 2");
    library::may_search_to_hand(g, item, &ASK, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_search_for_a_two_mana_equipment,
            "When Maximus enters, you may search your library for an Equipment card with mana value 2, reveal it, put it into your hand, then shuffle.",
        ),
        ability(
            cost("{1}").and(sacrifice(1, targets::filters::artifact)),
            effects::you_get_energy::<2>,
            "{1}, Sacrifice an artifact: You get {E}{E} (two energy counters).",
        ),
    ],
    ..oracle::MAXIMUS_KNIGHT_APPARENT
};
