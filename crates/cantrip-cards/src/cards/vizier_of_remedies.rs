use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If one or more -1/-1 counters would be put on a creature you control" (CR 122.6, 614.1a): one it would enter with too, judged as it
/// would exist there (CR 614.12); those of several sources with wither at one time are one placement (the ruling).
fn minus_one_counters_on_your_creature(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::plus_one_counters_applies(q, asker, proposal, CounterKind::MinusOne, &[CardType::Creature])
}

/// "... that many -1/-1 counters minus one are put on it instead": one becomes none.
fn that_many_minus_one(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Counters(c) = proposal {
        let counters = &mut c.counts[CounterKind::MinusOne as usize];
        *counters = counters.saturating_sub(1);
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Counters,
        minus_one_counters_on_your_creature,
        that_many_minus_one,
        "puts that many -1/-1 counters minus one instead",
    )],
    ..oracle::VIZIER_OF_REMEDIES
};
