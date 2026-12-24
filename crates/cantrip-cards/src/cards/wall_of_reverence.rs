use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, gain_life};
use cantrip_mechanics::{targets, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

const GAIN: Question = Question::new("GainLife", "gain life equal to {subject}'s power?", "", "Gain life", "Don't gain life");

/// "You may gain life equal to the power of target creature you control." (CR 608.2d, 119.3): the power it has as the ability
/// resolves, below zero gaining none (CR 107.1b). With the target gone or no longer yours nothing is asked (CR 608.2b).
fn may_gain_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, creature, Purpose::Ask(&GAIN))? {
        let power = targets::power_or_last_known(g, creature);
        gain_life(g, item, power)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        may_gain_its_power,
        "At the beginning of your end step, you may gain life equal to the power of target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::WALL_OF_REVERENCE
};
