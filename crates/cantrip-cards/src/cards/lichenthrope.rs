use cantrip_api::*;
use cantrip_mechanics::replacements::damage_is_not_dealt;
use cantrip_mechanics::{effects, prevention, triggers};
use cantrip_oracle as oracle;

/// "If damage would be dealt to this creature" (CR 614.1a, 120.3): any source's.
fn damage_to_this(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target == Target::Object(asker.source))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::Damage, damage_to_this, damage_is_not_dealt, "puts that many -1/-1 counters on it instead")
        .then(prevention::put_that_many_counters_on_this::<{ CounterKind::MinusOne as usize }>)],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::remove_a_counter_from_this::<{ CounterKind::MinusOne as usize }>,
        "At the beginning of your upkeep, remove a -1/-1 counter from this creature.",
    )],
    ..oracle::LICHENTHROPE
};
