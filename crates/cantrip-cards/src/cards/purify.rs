use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all artifacts and enchantments." (CR 701.8a): every permanent that is either or both, whoever controls it, destroyed at once.
fn destroy_all_artifacts_and_enchantments(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Enchantment)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_artifacts_and_enchantments), ..oracle::PURIFY };
