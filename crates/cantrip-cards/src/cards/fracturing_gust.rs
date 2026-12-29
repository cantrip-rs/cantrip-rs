use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all artifacts and enchantments. You gain 2 life for each permanent destroyed this way." (CR 701.8a, 119.3): the artifacts
/// and enchantments on the battlefield as it resolves, whoever controls them, destroyed together; two life for each that really was.
fn destroy_all_artifacts_and_enchantments_and_gain_two_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Enchantment))
        .collect();
    let destroyed = g.destroy_all(&doomed);
    g.end_sentence();
    g.gain_life(item.controller, 2 * destroyed.count() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_artifacts_and_enchantments_and_gain_two_each),
    ..oracle::FRACTURING_GUST
};
