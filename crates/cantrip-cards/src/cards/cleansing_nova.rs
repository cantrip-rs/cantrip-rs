use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Destroy all artifacts and enchantments.
///
/// Every permanent that is an artifact, an enchantment or both is destroyed together (CR 701.8a, 101.4); regeneration and
/// indestructible are the verb's business.
fn destroy_artifacts_and_enchantments(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Enchantment))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_all_creatures, "Destroy all creatures."),
    mode(destroy_artifacts_and_enchantments, "Destroy all artifacts and enchantments."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CLEANSING_NOVA };
