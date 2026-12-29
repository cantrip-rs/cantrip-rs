use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy target creature. You gain 1 life for each artifact you control." (CR 701.8a, 119.3, 608.2b): the artifacts are counted
/// as the spell resolves, after the creature has been destroyed.
fn destroy_target_creature_and_gain_one_for_each_artifact_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.destroy(creature);
    let artifacts = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Artifact)).count() as i32;
    g.gain_life(item.controller, artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_target_creature_and_gain_one_for_each_artifact_you_control),
    ..oracle::TIDY_CONCLUSION
};
