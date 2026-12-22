use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, other_of_subtype_you_control};
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Each other Merfolk you control with a +1/+1 counter on it has flying" (CR 613.1f, 702.9a): any other Merfolk permanent its
/// controller controls (`statics::other_of_subtype_you_control`) that has a +1/+1 counter on it as the layers apply (CR 122.1).
fn other_merfolk_you_control_with_a_counter(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>(view, source, affected, so_far)
        && view.state().obj(affected).counters(CounterKind::PlusOne) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::target_connives,
        "At the beginning of combat on your turn, target creature you control connives.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    statics: &[static_ability(
        Layer::Ability,
        other_merfolk_you_control_with_a_counter,
        have_flying,
        "Each other Merfolk you control with a +1/+1 counter on it has flying.",
    )],
    ..oracle::NAMOR_SCOURGE_OF_THE_SEAS
};
