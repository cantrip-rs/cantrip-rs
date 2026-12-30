use cantrip_api::*;
use cantrip_mechanics::prevention::put_that_many_counters_on_this;
use cantrip_mechanics::replacements::damage_is_not_dealt;
use cantrip_oracle as oracle;

/// "If damage would be dealt to this creature" (CR 614.1a): damage of any kind from any source, of more than none.
fn damage_to_this(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount > 0 && d.target == Target::Object(asker.source))
}

/// The damage is replaced, not prevented: damage that can't be prevented becomes counters too (the ruling).
pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        damage_to_this,
        damage_is_not_dealt,
        "puts that many +1/+1 counters on it instead of dealing the damage",
    )
    .then(put_that_many_counters_on_this::<{ CounterKind::PlusOne as usize }>)],
    ..oracle::PHYTOHYDRA
};
