use cantrip_api::*;
use cantrip_mechanics::{dash, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create two 2/2 red Human Knight creature tokens with trample and haste." (CR 111.1): both at once.
fn two_human_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_KNIGHT, 2)?;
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

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_KNIGHT];
