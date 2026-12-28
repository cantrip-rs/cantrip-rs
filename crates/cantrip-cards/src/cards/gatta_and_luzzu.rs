use cantrip_api::*;
use cantrip_mechanics::{prevention, targets, triggers};
use cantrip_oracle as oracle;

/// "And put that many +1/+1 counters on it" (CR 615.5): on the creature, by the effect's controller, once the damage event has
/// happened and before anything checks whether the creature dies of it - as many as all the damage the effect applied to in that
/// event, from every source. It says nothing of the damage being prevented, so damage that can't be is dealt and counted all the
/// same (CR 615.12, the ruling).
fn put_that_many_counters(_: &mut dyn Game, _: &Asker, creature: ObjectId, damage: &[Prevented]) -> Vec<Together> {
    vec![Together::PutCounters { on: creature, kind: CounterKind::PlusOne, count: Prevented::total(damage) }]
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        prevention::all_to_target_this_turn,
        "When Gatta and Luzzu enters, choose target creature you control. If damage would be dealt to that creature this turn, prevent that damage and put that many +1/+1 counters on it.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents the damage and puts that many +1/+1 counters on it",
        then: Some(PreventionThen::Regardless(put_that_many_counters)),
        text: "If damage would be dealt to that creature this turn, prevent that damage and put that many +1/+1 counters on it.",
        ..prevention::ANY_DAMAGE
    }],
    ..oracle::GATTA_AND_LUZZU
};
