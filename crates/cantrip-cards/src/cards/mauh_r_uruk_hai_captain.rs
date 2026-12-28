use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If one or more +1/+1 counters would be put on an Army, Goblin, or Orc you control" (CR 122.6, 614.1a): a permanent of one
/// of those subtypes, creature or not, under this card's controller, on the battlefield or entering with counters (CR 614.12),
/// whoever puts them. The subtypes are read through this card's words (CR 612.2).
fn counters_on_your_army_goblin_or_orc(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Counters(c) = proposal else { return false };
    let words = q.words(asker.source);
    c.controller == asker.controller
        && c.counts[CounterKind::PlusOne as usize] > 0
        && (c.entering || q.is_on_battlefield(c.object))
        && [Subtype::Army, Subtype::Goblin, Subtype::Orc].iter().any(|&s| q.chars(c.object).has_subtype(words.subtype(s)))
}

/// Menace is a core keyword. "... that many plus one +1/+1 counters are put on it instead": each replacement applies once
/// (CR 614.5), in the order the affected permanent's controller chooses (CR 616.1).
pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Counters,
        counters_on_your_army_goblin_or_orc,
        replacements::plus_one_counters_apply_to_proposal,
        "puts that many plus one +1/+1 counters instead",
    )],
    ..oracle::MAUH_R_URUK_HAI_CAPTAIN
};
