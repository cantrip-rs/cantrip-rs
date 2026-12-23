use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a card named Trustworthy Scout, reveal it, put it into your hand, then shuffle" (CR 701.23): the
/// search may find nothing (CR 701.23b). The ability functions from the graveyard (CR 113.6), where the card is exiled as cost.
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::named(g.card_id(&CARD)));
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(EXILE_THIS),
        fetch,
        "{1}{W}, Exile this card from your graveyard: Search your library for a card named Trustworthy Scout, reveal it, put it into your hand, then shuffle.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::TRUSTWORTHY_SCOUT
};
