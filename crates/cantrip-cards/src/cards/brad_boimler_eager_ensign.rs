use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers};
use cantrip_oracle as oracle;

/// "If one or more counters would be put on a permanent you control, that many plus one of each of those kinds of counters
/// are put on that permanent instead" (CR 122.6, 614.1a): the permanent's controller determines whether this replacement
/// applies, and each kind being put on it is increased by one.
fn counters_on_your_permanent(
    q: &dyn Query,
    asker: &Asker,
    _: ObjectId,
    proposal: &Proposal,
) -> bool {
    matches!(proposal, Proposal::Counters(c)
        if c.controller == asker.controller
            && (c.entering || q.is_on_battlefield(c.object))
            && c.counts.iter().any(|&count| count > 0))
}

fn one_more_of_each_kind(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    replacements::plus_one_of_each_kind_apply(proposal);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_TAPPED,
        replacements::make_replacement_this_turn,
        "Whenever Brad Boimler becomes tapped, until end of turn, if one or more counters would be put on a permanent you control, that many plus one of each of those kinds of counters are put on that permanent instead.",
    )],
    granted_replacements: &[granted_replacement(
        ReplacementKind::Counters,
        counters_on_your_permanent,
        one_more_of_each_kind,
        "puts that many plus one of each of those kinds of counters instead",
    )
    .text("if one or more counters would be put on a permanent you control, that many plus one of each of those kinds of counters are put on that permanent instead.")],
    ..oracle::BRAD_BOIMLER_EAGER_ENSIGN
};

