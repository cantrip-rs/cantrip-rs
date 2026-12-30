use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy up to one target artifact. Put a +1/+1 counter on up to one target creature" (CR 701.8a, 122.1a): the artifact is the
/// first target and the creature the second, each done only if it is still legal as the spell resolves (CR 608.2b).
fn destroy_artifact_and_counter_on_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    let Some(creature) = targets::object(g, item, 1) else {
        return Ok(());
    };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::ARTIFACT.between(0, 1), targets::CREATURE.between(0, 1)],
        destroy_artifact_and_counter_on_creature,
    ),
    ..oracle::EXPLOSIVE_ENTRY
};
