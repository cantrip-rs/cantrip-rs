use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, rad};
use cantrip_oracle as oracle;

/// "If damage would be dealt to this creature while it has a +1/+1 counter on it" (CR 615.1): damage of an amount above zero.
fn damage_to_it_while_it_has_a_counter(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if id == asker.source) && d.amount > 0 && q.obj(asker.source).counters(CounterKind::PlusOne) > 0
}

/// "... prevent that damage, remove that many +1/+1 counters from it, then give each player a rad counter for each +1/+1
/// counter removed this way" (CR 615.5): done once for all the damage dealt to it at one time, in the order printed. Only the
/// counters it has come off (CR 122.1), and each player gets as many rad counters as did come off. Damage that can't be
/// prevented is still dealt, and the counters are removed and the rad counters given all the same (CR 615.12).
fn remove_counters_and_give_rad(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let removed = g.remove_counters(asker.source, CounterKind::PlusOne, prevention::that_much(damage) as i32);
    rad::each_player_gets(g, removed as u32);
    Vec::new()
}

/// Flying is a core keyword.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<5>),
    preventions: &[PreventionDef {
        hint: "prevents the damage, removes that many +1/+1 counters, and gives each player rad counters",
        applies: damage_to_it_while_it_has_a_counter,
        amount: PreventionAmount::All,
        then: Some(remove_counters_and_give_rad),
    }],
    ..oracle::BLOATFLY_SWARM
};
