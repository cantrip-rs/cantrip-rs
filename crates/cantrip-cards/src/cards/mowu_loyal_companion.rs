use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If one or more +1/+1 counters would be put on Mowu" (CR 122.6, 614.1a): whoever puts them, and those Mowu would enter with (CR
/// 614.12), but none put on the card in another zone, where the ability does not function (CR 113.6). Mowu is this permanent whatever
/// its types are.
fn plus_one_counters_on_this(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Counters(c)
        if c.object == asker.source && c.counts[CounterKind::PlusOne as usize] > 0 && (c.entering || q.is_on_battlefield(c.object)))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Counters,
        plus_one_counters_on_this,
        replacements::plus_one_counters_apply_to_proposal,
        "puts that many plus one +1/+1 counters instead",
    )
    .own_everywhere()],
    ..oracle::MOWU_LOYAL_COMPANION
};
