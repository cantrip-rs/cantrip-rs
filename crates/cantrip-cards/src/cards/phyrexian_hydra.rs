use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on this creature for each 1 damage prevented this way" (CR 615.5, 122.1): for all the damage dealt to it at
/// one time, only what this effect prevented - none for damage that can't be prevented, which is dealt (the ruling; CR 615.12).
fn minus_one_counters_for_damage_prevented(_: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    vec![Together::PutCounters { on: asker.source, kind: CounterKind::MinusOne, count: prevention::prevented_this_way(damage) }]
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents the damage, and puts a -1/-1 counter on it for each 1 prevented",
        applies: prevention::damage_to_this,
        amount: PreventionAmount::All,
        then: Some(minus_one_counters_for_damage_prevented),
    }],
    ..oracle::PHYREXIAN_HYDRA
};
