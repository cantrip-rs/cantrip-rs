use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal a colorless card from among them and put it into your hand.
/// Then put the rest on the bottom of your library in any order." (CR 401.4, 701.20e, 105.2c): colorless as the card is where
/// it is, lands and devoid cards included.
fn stir(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::COLORLESS);
    library::look_at_top_select(g, item.controller, item.object, 5, rule, true, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], stir), ..oracle::ANCIENT_STIRRINGS };
