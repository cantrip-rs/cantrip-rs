use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a Human" (CR 701.21a, 205.3m): the word read through the source's text (CR 612). Deranged Outcast is a Human itself.
fn human(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Human))
}

/// "{1}{G}, Sacrifice a Human: Put two +1/+1 counters on target creature." (CR 602.2, 122.1a, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(Cost::sacrifice(1, human)),
        effects::two_plus_one_counters_on_target,
        "{1}{G}, Sacrifice a Human: Put two +1/+1 counters on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DERANGED_OUTCAST
};
