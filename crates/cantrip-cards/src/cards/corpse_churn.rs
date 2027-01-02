use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Mill three cards, then you may return a creature card from your graveyard to your hand." (CR 701.17, 608.2c): the choice is
/// made after the mill and is not a target, and none may be chosen.
fn mill_then_may_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card(g, item, 3, select::creature_cards(select::up_to(1)))
}

pub static CARD: CardDef = CardDef { spell: spell(&[], mill_then_may_return), ..oracle::CORPSE_CHURN };
