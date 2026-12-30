use cantrip_api::*;
use cantrip_mechanics::{commander, effects, mana, targets};
use cantrip_oracle as oracle;

/// "Target creature you control with a counter on it" (CR 115.1, 122.1): one of this ability's controller's creatures that has a
/// counter of any kind on it now (CR 608.2b), so one that has lost its counters is an illegal target.
fn creature_you_control_with_a_counter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller && q.obj(id).has_counters())
}

const CREATURE_YOU_CONTROL_WITH_A_COUNTER: TargetSpec = target(creature_you_control_with_a_counter);

/// "Target creature you control with a counter on it gains lifelink until end of turn" (CR 702.15, 611.2a): the creature is the
/// ability's first target, the land its source.
fn gain_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        effects::gain_lifelink_until_end_of_turn(g, item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        commander::MANA,
        ability(cost("{2}").and(TAP), gain_lifelink, "{2}, {T}: Target creature you control with a counter on it gains lifelink until end of turn.")
            .targets(&[CREATURE_YOU_CONTROL_WITH_A_COUNTER]),
    ],
    ..oracle::HIDDEN_HIDEOUT
};
