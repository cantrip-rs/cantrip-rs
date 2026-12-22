use cantrip_api::*;
use cantrip_mechanics::{dash, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create two 2/2 red Human Knight creature tokens with trample and haste." The token is the one
/// Forth Eorlingas makes (CR 111.1, 111.4): the same definition is used, not a copy.
fn two_human_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &super::forth_eorlingas::HUMAN_KNIGHT, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        two_human_knights,
        "When this creature enters, create two 2/2 red Human Knight creature tokens with trample and haste.",
    )],
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{4}{R}{W}"), "Dash {4}{R}{W}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::RIDERS_OF_ROHAN
};
