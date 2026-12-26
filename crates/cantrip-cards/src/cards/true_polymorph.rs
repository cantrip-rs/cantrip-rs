use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Another target artifact or creature" (CR 115.3): not the first target.
fn another_artifact_or_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::artifact_or_creature_filter(q, asker, t) && !q.chosen_targets().contains(&t)
}

/// "Target artifact or creature becomes a copy of another target artifact or creature" (CR 707.2), for good (CR 611.2a).
fn first_becomes_a_copy_of_the_second(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::first_target_becomes_a_copy_of_the_second(g, item, |copied| copied, Duration::Indefinite)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE, target(another_artifact_or_creature)], first_becomes_a_copy_of_the_second),
    ..oracle::TRUE_POLYMORPH
};
