use cantrip_api::*;
use cantrip_mechanics::{earthbend, replacements};
use cantrip_oracle as oracle;

/// "If one or more +1/+1 counters would be put on a permanent you control, that many plus one +1/+1 counters are put on it
/// instead" (CR 122.6, 614.1a): the counters' controller is you and the recipient is a permanent on the battlefield, of any
/// type, or one entering with them. Earthbend's counters on your land are the case that matters here.
fn plus_one_counters_on_your_permanents(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Counters(c) = proposal else { return false };
    c.controller == asker.controller && c.counts[CounterKind::PlusOne as usize] > 0 && (c.entering || q.is_on_battlefield(c.object))
}

/// The replacement of Solid Ground: that many plus one, once for each time counters are put on a permanent you control, and once for each Solid Ground
/// (CR 614.5).
const PLUS_ONE_ON_YOUR_PERMANENTS: ReplacementDef = replacement(
    ReplacementKind::Counters,
    plus_one_counters_on_your_permanents,
    replacements::plus_one_counters_apply_to_proposal,
    "puts that many plus one +1/+1 counters instead",
);

pub static CARD: CardDef = CardDef {
    abilities: &[earthbend::enters::<3>("When this enchantment enters, earthbend 3.")],
    delayed: &[earthbend::RETURN],
    replacements: &[PLUS_ONE_ON_YOUR_PERMANENTS],
    ..oracle::SOLID_GROUND
};
