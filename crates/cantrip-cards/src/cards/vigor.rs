use cantrip_api::*;
use cantrip_mechanics::{effects, prevention::prevented_this_way, triggers::PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE};
use cantrip_oracle as oracle;

/// "If damage would be dealt to another creature you control" (CR 615.1): damage of any kind, from any source, to a creature that is
/// under the controller's control as it would be dealt, other than Vigor itself (the word "another").
fn damage_to_another_creature_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id)
        if id != asker.source && q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature) && q.controller(id) == asker.controller)
}

/// "Put a +1/+1 counter on that creature for each 1 damage prevented this way" (CR 615.5, 122.1): the creature is the one the damage
/// was dealt to, and the counters are the damage the prevention took from all of that event (CR 615.13). Damage that can't be
/// prevented is dealt all the same, and gets no counters (CR 615.12).
fn counters_on_that_creature_for_damage_prevented(_: &mut dyn Game, _asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let Some(Proposal::Damage(d)) = damage.first().map(|r| r.before) else { return Vec::new() };
    let Target::Object(creature) = d.target else { return Vec::new() };
    vec![Together::PutCounters { on: creature, kind: CounterKind::PlusOne, count: prevented_this_way(damage) }]
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE, effects::shuffle_this_into_its_owners_library, "When Vigor is put into a graveyard from anywhere, shuffle it into its owner's library.")],
    preventions: &[PreventionDef {
        hint: "prevents damage dealt to another creature you control, and that creature gets a +1/+1 counter for each damage prevented",
        applies: damage_to_another_creature_you_control,
        amount: PreventionAmount::All,
        then: Some(counters_on_that_creature_for_damage_prevented),
    }],
    ..oracle::VIGOR
};
