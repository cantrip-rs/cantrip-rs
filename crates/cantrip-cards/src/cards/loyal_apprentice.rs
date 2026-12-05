use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{commander, haste_until_end_of_turn, tokens};
use cantrip_oracle as oracle;

pub use cantrip_mechanics::tokens::THOPTER;

/// "Create a 1/1 colorless Thopter artifact creature token with flying. That token gains haste until end of turn." (CR 111.1,
/// 611.2a, 702.10): the Thopter enters, then gains haste for the turn - a second sentence, so a second instruction.
fn hasty_thopter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &THOPTER, 1)?;
    g.end_sentence();
    instruction(g, |g| {
        for &token in &made {
            haste_until_end_of_turn(g, item.object, token);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        hasty_thopter,
        "Lieutenant — At the beginning of combat on your turn, if you control your commander, create a 1/1 colorless Thopter artifact creature token with flying. That token gains haste until end of turn.",
    )
    // The lieutenant's intervening "if" (CR 603.4, 207.2c): asked as combat begins and again as the ability resolves.
    .condition(commander::you_control_your_commander)],
    ..oracle::LOYAL_APPRENTICE
};

pub static EXTRA: &[&CardDef] = &[&THOPTER];
