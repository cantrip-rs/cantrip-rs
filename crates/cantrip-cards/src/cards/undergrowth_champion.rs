use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If damage would be dealt to this creature while it has a +1/+1 counter on it" (CR 615.1): read as the damage would be dealt.
fn damage_to_it_while_it_has_a_counter(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if id == asker.source) && q.obj(asker.source).counters(CounterKind::PlusOne) > 0
}

/// "... prevent that damage and remove a +1/+1 counter from this creature" (CR 615.5): one counter, however much damage it was
/// and from however many sources at the same time (ruling 2015-08-25). Damage that can't be prevented is still dealt, and the
/// counter is still removed (CR 615.12).
fn remove_a_counter_from_it(_g: &mut dyn Game, asker: &Asker, _damage: &[Replaced]) -> Vec<Together> {
    vec![Together::RemoveCounters { from: asker.source, kind: CounterKind::PlusOne, count: 1 }]
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents the damage, and removes a +1/+1 counter",
        applies: damage_to_it_while_it_has_a_counter,
        amount: PreventionAmount::All,
        then: Some(remove_a_counter_from_it),
    }],
    abilities: &[triggered(
        triggers::LANDFALL,
        effects::plus_one_counter_on_this,
        "Landfall \u{2014} Whenever a land you control enters, put a +1/+1 counter on this creature.",
    )],
    ..oracle::UNDERGROWTH_CHAMPION
};
