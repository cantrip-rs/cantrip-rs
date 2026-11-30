use cantrip_api::*;
use cantrip_mechanics::{ferocious, library, sacrifice_chosen, select};
use cantrip_oracle as oracle;

/// "Sacrifice a land. Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
/// If you control a creature with power 4 or greater, instead search your library for up to three basic land cards, put them
/// onto the battlefield tapped, then shuffle." (CR 701.21a, 701.23, 701.24, 608.2c): the land is sacrificed as the spell
/// resolves, not as a cost, chosen by its controller (or the only one there is), and the search happens whether or not one
/// was sacrificed - the sentences are not linked by "if you do". The last sentence changes only the search, so whether its
/// controller controls a creature with power 4 or greater is asked as the search would begin: after the sacrifice, with
/// the layers applied as the game is then (a land creature just sacrificed no longer counts).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    sacrifice_chosen(g, you, item.object, 1, |c| c.is(CardType::Land))?;
    let most = if ferocious::you_control(g, you) { 3 } else { 2 };
    library::find_to_battlefield(g, you, item.object, select::basic_land_cards(select::up_to(most)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ENTISH_RESTORATION };
