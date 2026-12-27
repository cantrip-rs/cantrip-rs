use cantrip_api::*;
use cantrip_mechanics::{lands, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for an Equipment or Vehicle card?", "Reveal it and put it into your hand, then shuffle", "Search", "Don't search");

/// "An Equipment or Vehicle card" (CR 205.3g), which may be left unfound (CR 701.23b): the types are read through the words of
/// this card's text (CR 612.2).
const EQUIPMENT_OR_VEHICLE_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::subtype_card_of_either::<{ lands::sub(Subtype::Equipment) }, { lands::sub(Subtype::Vehicle) }>()],
)
.called("Equipment or Vehicle");

/// "When this creature enters, you may search your library for an Equipment or Vehicle card, reveal it, put it into your
/// hand, then shuffle." (CR 603.6a, 701.23): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, EQUIPMENT_OR_VEHICLE_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, search,
        "When this creature enters, you may search your library for an Equipment or Vehicle card, reveal it, put it into your hand, then shuffle.")],
    ..oracle::DEADEYE_QUARTERMASTER
};
