use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Another target creature with a +1/+1 counter on it" (CR 115.1, 122.1): a creature with one or more +1/+1 counters now, under
/// anyone's control, that is not Kurbis itself. Kurbis is the source, so `asker.source` is the one it leaves out.
fn another_creature_with_a_plus_one_counter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_WITH_A_PLUS_ONE_COUNTER.filter)(q, asker, t) && matches!(t, Target::Object(id) if id != asker.source)
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counter_per_mana_spent),
    abilities: &[ability(
        remove_counters(CounterKind::PlusOne, 1),
        prevention::all_to_target_this_turn,
        "Remove a +1/+1 counter from Kurbis: Prevent all damage that would be dealt this turn to another target creature with a +1/+1 counter on it.",
    )
    .targets(&[target(another_creature_with_a_plus_one_counter)])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt this turn to another target creature with a +1/+1 counter on it.")],
    ..oracle::KURBIS_HARVEST_CELEBRANT
};
