use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return up to one other target artifact or creature you control to its owner's hand. If it was an artifact, put a +1/+1 counter on
/// Rescue" (CR 608.2b, 122.1a): the target still legal returns; whether it was an artifact is read as it returns, and the counter goes
/// on Rescue, not on the target.
fn return_up_to_one_other_artifact_or_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let artifact = g.chars(permanent).is(CardType::Artifact);
    g.return_to_hand(&[permanent]);
    if artifact {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_up_to_one_other_artifact_or_creature_you_control,
        "When Rescue enters, return up to one other target artifact or creature you control to its owner's hand. If it was an artifact, put a +1/+1 counter on Rescue.",
    )
    .targets(&[targets::ANOTHER_ARTIFACT_OR_CREATURE_YOU_CONTROL.between(0, 1)])],
    ..oracle::RESCUE_PEPPER_POTTS
};
