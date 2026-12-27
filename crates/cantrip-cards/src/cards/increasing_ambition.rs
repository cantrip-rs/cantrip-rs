use cantrip_api::*;
use cantrip_mechanics::{flashback, library, select, zone_cast_from};
use cantrip_oracle as oracle;

/// "Search your library for a card and put that card into your hand. If this spell was cast from a graveyard, instead search your
/// library for two cards and put those cards into your hand. Then shuffle." (CR 701.23, 601.2a: the zone it was cast from.) A
/// search for "a card" states no quality, so as many as asked for must be found if the library holds them (CR 701.23d). None is
/// revealed.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = if zone_cast_from(g, item.object) == Some(ZoneKind::Graveyard) { 2 } else { 1 };
    library::find_to_hand(g, item.controller, item.object, select::cards(select::as_many_as_can(n)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search),
    ways: &[flashback::way(cost("{7}{B}"), "Flashback {7}{B}")],
    ..oracle::INCREASING_AMBITION
};
