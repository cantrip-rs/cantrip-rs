use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another artifact is put into a graveyard from the battlefield" (CR 603.10a): any artifact but this one, anyone's, as
/// it last was on the battlefield. The artifact is the trigger's subject.
fn another_artifact_is_put_into_a_graveyard(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, source, triggers::Which::Another, event, |q, old| q.chars(old).is(CardType::Artifact))?;
    Fired::about(Target::Object(old))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, another_artifact_is_put_into_a_graveyard),
        effects::ping_subject_controller::<2>,
        "Whenever another artifact is put into a graveyard from the battlefield, this artifact deals 2 damage to that artifact's controller.",
    )],
    ..oracle::MAGNETIC_MINE
};
