use cantrip_api::*;
use cantrip_mechanics::effects::this_gains_flying;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, reveal the top four cards of your library. Put all Merfolk cards revealed this way into your hand
/// and the rest on the bottom of your library in any order." (CR 701.20a, 401.4): the type is read through the source's words
/// (CR 612.2). Merfolk cards are any cards with the type, not only permanents you control.
fn reveal_four_merfolk_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let merfolk = g.words(item.object).subtype(Subtype::Merfolk);
    library::reveal_top_all_to_hand_rest_to_bottom_in_any_order(g, item, 4, &|chars| chars.has_subtype(merfolk))
}

/// "{3}{U}: This creature gains flying until end of turn." (CR 702.9a)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, reveal_four_merfolk_to_hand, "When this creature enters, reveal the top four cards of your library. Put all Merfolk cards revealed this way into your hand and the rest on the bottom of your library in any order."),
        ability(cost("{3}{U}"), this_gains_flying, "{3}{U}: This creature gains flying until end of turn."),
    ],
    ..oracle::TIDAL_COURIER
};
