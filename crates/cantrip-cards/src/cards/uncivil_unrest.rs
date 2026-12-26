use cantrip_api::*;
use cantrip_mechanics::statics::nontoken_creatures_you_control;
use cantrip_mechanics::{replacements, riot};
use cantrip_oracle as oracle;

/// "If a creature you control with a +1/+1 counter on it would deal damage to a permanent or player" (CR 614.1a, 122.1a): the
/// creature and its counters as they are when the damage would be dealt, or as they last were if it has left (CR 608.2h).
fn creature_you_control_with_a_counter_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::creature_you_control_would_deal_damage(q, asker, proposal)
        && matches!(proposal, Proposal::Damage(d) if q.obj(d.source).counters(CounterKind::PlusOne) > 0)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, nontoken_creatures_you_control, riot::have_riot, "Nontoken creatures you control have riot."),
    ],
    replacements: &[replacement(
        ReplacementKind::Damage,
        creature_you_control_with_a_counter_would_deal_damage,
        replacements::double_that_damage,
        "If a creature you control with a +1/+1 counter on it would deal damage to a permanent or player, it deals double that damage instead.",
    )],
    ..oracle::UNCIVIL_UNREST
};
