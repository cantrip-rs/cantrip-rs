use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature you control gets +2/+0 and gains trample and haste until end of turn" (CR 611.2a, 613.4c, 702.19, 702.10):
/// one instruction, the creature being the ability's first target; nothing if it is no longer a legal target (CR 608.2b).
fn target_gets_plus_two_and_trample_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        pump(g, item.object, creature, 2, 0);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Haste);
    });
    Ok(())
}

/// The nightbound face. Daybound and nightbound are the core's, read from the card's JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        target_gets_plus_two_and_trample_and_haste,
        "At the beginning of combat on your turn, target creature you control gets +2/+0 and gains trample and haste until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::STORM_CHARGED_SLASHER
};

/// The daybound face. Daybound and nightbound are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::target_creature_gets_and_gains_haste::<1, 0>,
        "At the beginning of combat on your turn, target creature you control gets +1/+0 and gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    back: Some(&BACK),
    ..oracle::RECKLESS_STORMSEEKER
};
