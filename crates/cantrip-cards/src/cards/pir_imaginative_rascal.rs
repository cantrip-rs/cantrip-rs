use cantrip_api::*;
use cantrip_mechanics::{partner_with, replacements};
use cantrip_oracle as oracle;

/// "If one or more counters would be put on a permanent your team controls" (CR 122.6, 614.1a). Outside a team game your team is
/// you, so the permanent is one you control, on the battlefield or entering with counters (CR 614.12). Unlike Doc Samson, the player who puts the counters does not matter: an opponent's effect is replaced too.
fn counters_on_a_permanent_you_control(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Counters(c) = proposal else { return false };
    c.controller == asker.controller && (c.entering || q.is_on_battlefield(c.object)) && c.counts.iter().any(|&n| n > 0)
}

/// "... that many plus one of each of those kinds of counters are put on that permanent instead" (CR 122.6, 614.1a).
fn that_many_plus_one(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    replacements::plus_one_of_each_kind_apply(proposal);
}

pub static CARD: CardDef = CardDef {
    abilities: &[partner_with!(
        "Toothy, Imaginary Friend",
        "Partner with Toothy, Imaginary Friend (When this creature enters, target player may put Toothy into their hand from their library, then shuffle.)"
    )],
    replacements: &[replacement(
        ReplacementKind::Counters,
        counters_on_a_permanent_you_control,
        that_many_plus_one,
        "If one or more counters would be put on a permanent your team controls, that many plus one of each of those kinds of counters are put on that permanent instead.",
    )],
    ..oracle::PIR_IMAGINATIVE_RASCAL
};
