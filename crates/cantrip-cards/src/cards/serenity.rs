use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Destroy all artifacts and enchantments. They can't be regenerated." (CR 701.8a, 701.19c): all at once, this enchantment
/// among them.
fn destroy_artifacts_and_enchantments(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let c = g.chars(id);
            c.is(CardType::Artifact) || c.is(CardType::Enchantment)
        })
        .collect();
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        destroy_artifacts_and_enchantments,
        "At the beginning of your upkeep, destroy all artifacts and enchantments. They can't be regenerated.",
    )],
    ..oracle::SERENITY
};
