use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Combat damage from a creature with no +1/+1 counters on it (CR 615.1, 122.1): read as the damage would be dealt.
fn combat_from_creature_without_plus_counters(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && q.state().obj(d.source).counters(CounterKind::PlusOne) == 0
}

const COMBAT_FROM_NO_PLUS_COUNTERS: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents combat damage from creatures with no +1/+1 counters",
    damage: "combat damage",
    of_it: None,
    applies: combat_from_creature_without_plus_counters,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all combat damage that would be dealt this turn by creatures with no +1/+1 counters on them.",
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[COMBAT_FROM_NO_PLUS_COUNTERS],
    ..oracle::HINDERVINES
};
