use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

fn artifact_or_enchantment(q: &dyn Query, id: ObjectId) -> bool {
    let c = q.chars(id);
    c.is(CardType::Artifact) || c.is(CardType::Enchantment)
}

/// The slot for one opponent of "for each opponent, destroy up to one target artifact or enchantment that player controls"
/// (CR 601.2c, 115.1).
fn artifact_or_enchantment_the_slots_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && artifact_or_enchantment(q, id))
}

const FOR_EACH_OPPONENT: TargetSpec = target(artifact_or_enchantment_the_slots_opponent_controls)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Artifact or enchantment {player} controls");

/// "When you cycle this card, destroy all artifacts and enchantments." (CR 702.29c, 701.8a): all at once, everyone's.
fn destroy_all_artifacts_and_enchantments(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| artifact_or_enchantment(g, id)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[FOR_EACH_OPPONENT], effects::destroy_each_target),
    abilities: &[
        triggers::cycling(mana("{6}{W}{W}"), "Cycling {6}{W}{W} ({6}{W}{W}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, destroy_all_artifacts_and_enchantments, "When you cycle this card, destroy all artifacts and enchantments."),
    ],
    ..oracle::DISMANTLING_WAVE
};
