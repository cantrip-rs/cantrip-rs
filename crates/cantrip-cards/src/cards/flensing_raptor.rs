use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target creature you control with toxic" (CR 115.1, 702.164a): the total toxic value the layers give it now.
fn another_creature_you_control_with_toxic(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::other_creature_you_control_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).toxic > 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_gets_and_gains_flying::<1, 1>,
        "When this creature enters, another target creature you control with toxic gets +1/+1 and gains flying until end of turn.",
    )
    .targets(&[target(another_creature_you_control_with_toxic)])],
    ..oracle::FLENSING_RAPTOR
};
