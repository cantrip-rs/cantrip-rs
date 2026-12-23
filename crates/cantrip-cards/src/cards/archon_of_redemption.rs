use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("GainLife", "gain life equal to the creature's power?", "Read as the ability resolves", "Gain life", "Don't gain life");

/// "You may gain life equal to that creature's power" (CR 119.3, 608.2h): the power as the ability resolves, or as it last was on the
/// battlefield if the creature has left. `Game::gain_life` takes a power below 0 as no life (CR 107.1b).
fn may_gain_life_equal_to_that_creatures_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.gain_life(item.controller, targets::power_or_last_known(g, creature));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_OR_ANOTHER_CREATURE_YOU_CONTROL_WITH_FLYING_ENTERS,
        may_gain_life_equal_to_that_creatures_power,
        "Whenever this creature or another creature you control with flying enters, you may gain life equal to that creature's power.",
    )],
    ..oracle::ARCHON_OF_REDEMPTION
};
