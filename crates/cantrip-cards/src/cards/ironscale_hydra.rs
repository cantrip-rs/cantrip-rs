use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "If a creature would deal combat damage to this creature, prevent that damage and put a +1/+1 counter on this creature." The
/// damage is combat damage (CR 510.2) from a creature, whatever creature it is, to this one (CR 615.1); damage that is not combat
/// damage, or comes from a non-creature source, is not prevented.
fn combat_damage_from_a_creature_to_this(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.combat && prevention::damage_to_this_by_a_creature(q, asker, d)
}

/// "... put a +1/+1 counter on this creature" (CR 615.5): one counter for each creature whose combat damage is prevented (the
/// official ruling), however much damage each of them would deal. Creatures that deal their damage together are one event here,
/// with one entry of `damage` for each of them.
fn one_counter_for_each_creature(_: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    vec![Together::PutCounters { on: asker.source, kind: CounterKind::PlusOne, count: damage.len() as u32 }]
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents the combat damage, and puts a +1/+1 counter on it",
        applies: combat_damage_from_a_creature_to_this,
        amount: PreventionAmount::All,
        then: Some(one_counter_for_each_creature),
    }],
    ..oracle::IRONSCALE_HYDRA
};
