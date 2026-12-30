use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "If equipped creature would be dealt damage, prevent that damage and put that many +1/+1 counters on it." The damage is to the
/// creature this Equipment is attached to (CR 615.1): the `applies` reads the attachment, as `attached_to` does for
/// Arachnus Web, and the counters go on that same creature (CR 615.5).
fn damage_to_equipped_creature(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(o) if q.attached_to(asker.source) == Some(o))
}

/// The counters go on the equipped creature, as many as the damage the prevention took from the event (CR 615.12, 615.13). If the
/// Equipment is no longer attached there is no creature to put them on (CR 400.7), and nothing is put.
fn counters_on_equipped_creature(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    match g.attached_to(asker.source) {
        Some(creature) => vec![Together::PutCounters { on: creature, kind: CounterKind::PlusOne, count: prevention::that_much(damage) }],
        None => vec![],
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    preventions: &[PreventionDef {
        hint: "prevents the damage, and puts that many +1/+1 counters on the equipped creature",
        applies: damage_to_equipped_creature,
        amount: PreventionAmount::All,
        then: Some(counters_on_equipped_creature),
    }],
    ..oracle::PANTHER_HABIT
};
