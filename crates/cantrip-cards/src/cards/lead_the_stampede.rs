use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal any number of creature cards from among them and put the
/// revealed cards into your hand. Put the rest on the bottom of your library in any order." (CR 401.4, 701.20a, 701.20e).
fn stampede(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::creature_cards(select::ANY_NUMBER);
    library::look_at_top_select(g, item.controller, item.object, 5, rule, true, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], stampede), ..oracle::LEAD_THE_STAMPEDE };
