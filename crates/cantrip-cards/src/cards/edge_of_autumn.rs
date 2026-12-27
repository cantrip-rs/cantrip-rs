use cantrip_api::*;
use cantrip_mechanics::{lands, lands_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "If you control four or fewer lands, search your library for a basic land card, put it onto the battlefield tapped, then shuffle":
/// the lands are counted as the spell resolves (CR 608.2c); with five or more there is no search and no shuffle.
fn fetch_with_four_or_fewer_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if lands_you_control(g, item.controller) <= 4 {
        lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], fetch_with_four_or_fewer_lands),
    // A cycling cost that is no mana (CR 702.29a): the land is sacrificed and this card discarded as one cost.
    abilities: &[triggers::cycling_with_cost(
        sacrifice(1, targets::filters::land),
        "Cycling\u{2014}Sacrifice a land. (Sacrifice a land, Discard this card: Draw a card.)",
    )],
    ..oracle::EDGE_OF_AUTUMN
};
