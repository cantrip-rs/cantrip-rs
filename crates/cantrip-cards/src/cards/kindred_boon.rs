use cantrip_api::*;
use cantrip_mechanics::{chosen_type::enters_choosing_a_creature_type, effects, statics, targets};
use cantrip_oracle as oracle;

/// "Target creature you control of the chosen type" (CR 115.1, 607.2d): the type chosen for this very ability's text, so with
/// no chosen type nothing is a legal target and the ability can't be activated (the ruling).
fn creature_you_control_of_the_chosen_type(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Some(chosen) = q.state().chosen_subtype(q.linked_to(asker)) else { return false };
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).has_subtype(chosen))
}

/// "Each creature you control with a divinity counter on it" (CR 611.3a, 613.1f): whatever its type.
fn your_creatures_with_a_divinity_counter(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && q.state().obj(affected).counters(CounterKind::Divinity) > 0
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    abilities: &[ability(
        cost("{1}{W}"),
        effects::put_counters_on_target::<{ CounterKind::Divinity as usize }, 1>,
        "{1}{W}: Put a divinity counter on target creature you control of the chosen type.",
    )
    .targets(&[target(creature_you_control_of_the_chosen_type)])],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_with_a_divinity_counter,
        statics::have_indestructible,
        "Each creature you control with a divinity counter on it has indestructible.",
    )],
    ..oracle::KINDRED_BOON
};
