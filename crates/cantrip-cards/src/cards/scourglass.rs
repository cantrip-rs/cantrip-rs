use cantrip_api::*;
use cantrip_mechanics::your_upkeep;
use cantrip_oracle as oracle;

/// "Destroy all permanents except for artifacts and lands." (CR 701.8a): all at once; a permanent that is an artifact or a
/// land is spared whatever other card types it has (the ruling).
fn destroy_all_but_artifacts_and_lands(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| !g.chars(id).is(CardType::Artifact) && !g.chars(id).is(CardType::Land))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(SACRIFICE_THIS),
        destroy_all_but_artifacts_and_lands,
        "{T}, Sacrifice this artifact: Destroy all permanents except for artifacts and lands. Activate only during your upkeep.",
    )
    .condition(your_upkeep)],
    ..oracle::SCOURGLASS
};
