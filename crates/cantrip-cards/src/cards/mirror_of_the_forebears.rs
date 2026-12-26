use cantrip_api::*;
use cantrip_mechanics::{chosen_type::enters_choosing_a_creature_type, copy, targets};
use cantrip_oracle as oracle;

/// "Target creature you control of the chosen type" (CR 115.1, 607.2d): the type chosen for this very ability's text, so none when the
/// ability came to its source without that choice, and then nothing is a legal target.
fn creature_you_control_of_the_chosen_type(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Some(chosen) = q.state().chosen_subtype(q.linked_to(asker)) else { return false };
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).has_subtype(chosen))
}

/// "Until end of turn, this artifact becomes a copy of target [...], except it's an artifact in addition to its other types" (CR
/// 707.9b).
fn become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::this_becomes_a_copy_of_target(g, item, |copied| copied.with_type(CardType::Artifact), Duration::EndOfTurn)
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    abilities: &[ability(
        cost("{1}"),
        become_a_copy,
        "{1}: Until end of turn, this artifact becomes a copy of target creature you control of the chosen type, except it's an artifact in addition to its other types.",
    )
    .targets(&[target(creature_you_control_of_the_chosen_type)])],
    ..oracle::MIRROR_OF_THE_FOREBEARS
};
