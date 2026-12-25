use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, tap all artifacts." (CR 701.26a): every artifact on the battlefield, whoever controls
/// it; none is a target.
fn tap_all_artifacts(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let artifacts: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Artifact)).collect();
    g.tap_together(&artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, tap_all_artifacts, "Whenever this creature attacks, tap all artifacts.")],
    ..oracle::ROARING_SLAGWURM
};
