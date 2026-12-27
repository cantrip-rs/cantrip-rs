use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Mill three cards, then you may return a creature or land card from your graveyard to your hand." (CR 701.17a, 608.2c)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card(g, item, 3, select::CREATURE_OR_LAND_CARD)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::GRAPPLE_WITH_THE_PAST };
