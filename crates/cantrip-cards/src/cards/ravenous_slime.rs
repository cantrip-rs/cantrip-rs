use cantrip_api::*;
use cantrip_mechanics::{replacements, targets};
use cantrip_oracle as oracle;

/// "... and put a number of +1/+1 counters equal to that creature's power on this creature" (CR 614.1a): as many counters as
/// the powers of the creatures exiled in this event, each read as it last was on the battlefield (CR 608.2h), summed. The
/// Slime gets them all in one event; a creature that left without an effect putting it in exile counts for nothing here.
fn counters_equal_to_each_exiled_power(q: &mut dyn Game, asker: &Asker, exiled: &[Replaced]) -> Vec<Together> {
    let count = exiled
        .iter()
        .map(|r| match &r.before {
            Proposal::ZoneChange(z) => targets::power_or_last_known(q, z.object).max(0) as u32,
            _ => 0,
        })
        .sum();
    vec![Together::PutCounters { on: asker.source, kind: CounterKind::PlusOne, count }]
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBeBlockedByPowerTwoOrLess]),
    replacements: &[
        replacement(
            ReplacementKind::ZoneChange,
            replacements::opponents_creature_would_die,
            replacements::exile_instead_apply,
            "If a creature an opponent controls would die, instead exile it and put a number of +1/+1 counters equal to that creature's power on this creature.",
        )
        .then(counters_equal_to_each_exiled_power),
    ],
    ..oracle::RAVENOUS_SLIME
};
