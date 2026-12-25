use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, tap up to one target creature. You gain life equal to that creature's power." (CR 119.3, 608.2h):
/// the target is read as the ability resolves; with no target, or none still legal, nothing happens and no life is gained
/// (CR 608.2b). The power is read after the tap. A power of zero or less gains no life.
fn tap_and_gain_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    g.end_sentence();
    let power = g.chars(creature).power.unwrap_or_default();
    g.gain_life(item.controller, power.max(0));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, tap_and_gain_its_power, "When this creature enters, tap up to one target creature. You gain life equal to that creature's power.")
        .targets(&[targets::CREATURE.between(0, 1)])],
    ..oracle::BRIGHTMARE
};
