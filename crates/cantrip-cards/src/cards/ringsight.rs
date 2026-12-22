use cantrip_api::*;
use cantrip_mechanics::library::find_to_hand;
use cantrip_mechanics::select::{self, up_to, Selection};
use cantrip_mechanics::the_ring;
use cantrip_oracle as oracle;

/// A card of one or more of the colors `colors` (a `ColorSet`'s bits).
fn of_one_of_the_colors(q: &dyn Query, choice: &Choice, colors: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).colors.intersects(ColorSet(colors as u8)))
}

/// "The Ring tempts you. Search your library for a card that shares a color with a legendary creature you control, reveal it, put it
/// into your hand, then shuffle." (CR 701.54a, 701.23a, 105.1): the Ring tempts first, so the Ring-bearer just chosen is legendary and
/// its colors count (CR 701.54c). A card shares a color with some legendary creature you control if it is of any color any of them is.
/// With no such color nothing can be found, and the library is searched and shuffled all the same (CR 701.23b).
fn the_ring_tempts_you_then_search_for_a_card_sharing_a_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    the_ring::the_ring_tempts_you(g, item)?;
    let colors = g
        .permanents_of(item.controller)
        .into_iter()
        .map(|id| g.chars(id))
        .filter(|chars| chars.is(CardType::Creature) && chars.supertypes.legendary)
        .fold(0, |colors, chars| colors | chars.colors.0);
    let sharing = select::part(&(of_one_of_the_colors as SelectFn), u32::from(colors), "that shares a color with a legendary creature you control");
    find_to_hand(g, item.controller, item.object, Selection::new(up_to(1)).with(sharing), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], the_ring_tempts_you_then_search_for_a_card_sharing_a_color),
    ..oracle::RINGSIGHT
};
