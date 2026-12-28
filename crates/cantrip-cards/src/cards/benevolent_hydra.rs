use cantrip_api::*;
use cantrip_mechanics::replacements::{plus_one_counters_applies, plus_one_counters_apply_to_proposal};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If one or more +1/+1 counters would be put on another creature you control" (CR 122.6, 614.1a): one that enters with them
/// too; never the Hydra itself.
fn counters_on_another_creature_you_control(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Counters(c) if c.object != asker.source)
        && plus_one_counters_applies(q, asker, proposal, CounterKind::PlusOne, &[CardType::Creature])
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with X +1/+1 counters on it." (CR 614.1c, 107.3m)
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    replacements: &[replacement(
        ReplacementKind::Counters,
        counters_on_another_creature_you_control,
        plus_one_counters_apply_to_proposal,
        "puts that many plus one +1/+1 counters instead",
    )],
    abilities: &[ability(
        TAP.and(remove_counters(CounterKind::PlusOne, 1)),
        effects::plus_one_counter_on_target,
        "{T}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on another target creature you control.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::BENEVOLENT_HYDRA
};
