use cantrip_api::*;
use cantrip_mechanics::affinity;
use cantrip_oracle as oracle;

/// "Untap all artifacts." (CR 701.26b): every artifact on the battlefield, whoever controls it (the ruling), untapped
/// together (CR 101.4).
fn untap_all_artifacts(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let artifacts: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Artifact)).collect();
    g.untap_together(&artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    spell: spell(&[], untap_all_artifacts),
    ..oracle::BLINKMOTH_INFUSION
};
