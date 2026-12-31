use cantrip_api::*;
use cantrip_mechanics::{history, tokens};
use cantrip_oracle as oracle;

/// "Create an X/X black Horror creature token, where X is the number of creatures that died this turn": X is counted as the spell
/// resolves (CR 608.2h), and the token is sized with `create_sized` (CR 707.2). With no creature dead, the 0/0 token dies at once
/// (CR 704.5f).
fn create_a_horror_sized_by_the_dead(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = i32::try_from(history::creatures_died_this_turn(g, None)).unwrap_or(i32::MAX);
    tokens::create_sized(g, item.object, item.controller, &tokens::BLACK_HORROR_0_0, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_a_horror_sized_by_the_dead), ..oracle::SPOILS_OF_BLOOD };

pub static EXTRA: &[&CardDef] = &[&tokens::BLACK_HORROR_0_0];
