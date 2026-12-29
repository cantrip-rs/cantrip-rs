use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle. You gain 2 life." A search
/// may find nothing (CR 701.23b), and the life is gained either way.
fn fetch_plains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::BASIC_PLAINS_CARD, true)?;
    g.end_sentence();
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(DISCARD_THIS),
        fetch_plains,
        "Channel — {2}, Discard this card: Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle. You gain 2 life.",
    )
    .from(ZoneKind::Hand)],
    ..oracle::SUNBLADE_SAMURAI
};
