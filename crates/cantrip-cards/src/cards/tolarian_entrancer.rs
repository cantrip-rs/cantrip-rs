use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked by a creature, gain control of that creature at end of combat" (CR 603.7): sets up
/// delayed ability 0 about the blocking creature.
fn gain_control_of_blocker_at_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_end_of_combat(g, item, 0, item.subject);
    Ok(())
}

/// The delayed ability: whoever controlled the ability that set it up takes the blocking creature, even if the Entrancer has changed
/// hands or left since (CR 603.7d, 611.2a).
fn gain_control_of_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(blocker) = item.subject.object() {
        g.gain_control(item.object, blocker, item.controller, Duration::Indefinite);
    }
    Ok(())
}

const GAIN_CONTROL_AT_END_OF_COMBAT: AbilityDef =
    delayed_trigger(gain_control_of_that_creature, "Gain control of that creature at end of combat.");

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        gain_control_of_blocker_at_end_of_combat,
        "Whenever this creature becomes blocked by a creature, gain control of that creature at end of combat.",
    )],
    delayed: &[GAIN_CONTROL_AT_END_OF_COMBAT],
    ..oracle::TOLARIAN_ENTRANCER
};
