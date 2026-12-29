use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on target creature you control. That creature can't be blocked this turn." (CR 122.1, 509.1b, 608.2c): two
/// instructions, one after the other, for the target if it is still legal (CR 608.2b).
fn two_counters_and_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::two_plus_one_counters_on_target(g, item)?;
    g.end_sentence();
    effects::target_creature_cant_be_blocked_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], two_counters_and_cant_be_blocked),
    ..oracle::STEALTH_MISSION
};
