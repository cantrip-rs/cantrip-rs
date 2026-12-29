use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If one or more counters would be put on an artifact or creature you control" and "If you would get one or more counters"
/// (CR 614.1a, 122.1, 122.6): whoever puts them. A permanent entering with counters is judged as it would exist on the
/// battlefield (CR 614.12).
fn counters_on_your_artifact_or_creature_or_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    if let Proposal::Counters(c) = proposal {
        let recipient = q.chars(c.object);
        return c.controller == asker.controller
            && c.counts.iter().any(|&n| n > 0)
            && (c.entering || q.is_on_battlefield(c.object))
            && (recipient.is(CardType::Artifact) || recipient.is(CardType::Creature));
    }
    matches!(proposal, Proposal::PlayerCounters(c) if c.player == asker.controller && c.counts().iter().any(|&n| n > 0))
}

/// "... that many plus one of each of those kinds of counters are put on that permanent instead" and "you get that many plus
/// one of each of those kinds of counters instead".
fn that_many_plus_one(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    replacements::plus_one_of_each_kind_apply(proposal);
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Counters,
        counters_on_your_artifact_or_creature_or_you,
        that_many_plus_one,
        "that many plus one of each of those kinds of counters instead",
    )],
    ..oracle::WINDING_CONSTRICTOR
};
