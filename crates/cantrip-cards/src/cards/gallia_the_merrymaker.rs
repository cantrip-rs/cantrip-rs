use cantrip_api::*;
use cantrip_mechanics::history::entered_this_turn;
use cantrip_mechanics::statics::{have_haste, your_other_creatures_with_plus_one_counters};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature that entered this turn" (CR 115.1, 400.7), asked of the event history.
fn entered_this_turn_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if entered_this_turn(q.history(), id))
}

/// "Put a +1/+1 counter on target creature that entered this turn."
fn counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::effects::plus_one_counter_on_target(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(TAP),
        counter,
        "{1}{R}, {T}: Put a +1/+1 counter on target creature that entered this turn.",
    )
    .targets(&[target(entered_this_turn_creature)])],
    statics: &[static_ability(
        Layer::Ability,
        your_other_creatures_with_plus_one_counters,
        have_haste,
        "Each other creature you control with a +1/+1 counter on it has haste.",
    )],
    ..oracle::GALLIA_THE_MERRYMAKER
};
