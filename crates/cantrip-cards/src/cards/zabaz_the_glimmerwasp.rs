use cantrip_api::*;
use cantrip_mechanics::replacements::{plus_one_counters_applies, plus_one_counters_apply_to_proposal};
use cantrip_mechanics::{effects, modular, targets};
use cantrip_oracle as oracle;

/// "If a modular triggered ability would put one or more +1/+1 counters on a creature you control" (CR 614.1a, 702.43a): the
/// ability may be any player's, only the creature must be yours.
fn a_modular_trigger_puts_counters_on_your_creature(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    plus_one_counters_applies(q, asker, proposal, CounterKind::PlusOne, &[CardType::Creature]) && modular::is_putting_counters(q)
}

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<1>),
    replacements: &[replacement(
        ReplacementKind::Counters,
        a_modular_trigger_puts_counters_on_your_creature,
        plus_one_counters_apply_to_proposal,
        "a modular ability puts that many plus one +1/+1 counters instead",
    )],
    abilities: &[
        modular::TRIGGER,
        ability(cost("{R}"), effects::destroy_first_target, "{R}: Destroy target artifact you control.").targets(&[targets::ARTIFACT_YOU_CONTROL]),
        ability(cost("{W}"), effects::this_gains_flying, "{W}: Zabaz gains flying until end of turn."),
    ],
    ..oracle::ZABAZ_THE_GLIMMERWASP
};
