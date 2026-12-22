use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a creature card with mana value X or less, reveal it, put it into your hand, then shuffle"
/// (CR 701.23b): a quality, so the search may find none. X is the value announced as the ability is activated (CR 107.3a),
/// and the mana value compared to it is that of each card in the library (CR 202.3).
fn search_creature_with_mana_value_x_or_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x as u32;
    let rule = select::creature_cards(select::up_to(1)).with(select::mana_value_at_most(x)).called("creature card with mana value X or less");
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}").and(TAP), search_creature_with_mana_value_x_or_less, "{X}, {T}: Search your library for a creature card with mana value X or less, reveal it, put it into your hand, then shuffle.")],
    ..oracle::CITANUL_FLUTE
};
