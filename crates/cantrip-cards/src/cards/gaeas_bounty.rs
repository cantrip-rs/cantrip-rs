use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two Forest cards, reveal those cards, put them into your hand, then shuffle." (CR 701.23,
/// 701.20a, 701.24a): any cards with the land type Forest, nonbasic ones too; fewer may be found, or none (CR 701.23b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::forest_cards(select::up_to(2)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::GAEAS_BOUNTY };
