use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all non-Aura enchantments." (CR 701.8a, 608.2c): every enchantment on the battlefield without the subtype Aura as the
/// spell resolves, whoever controls it, destroyed at once, the subtype read through the words of the spell's text (CR 612.2).
fn destroy_all_non_aura_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let aura = g.words(item.object).subtype(Subtype::Aura);
    let spared = |id: ObjectId| !g.chars(id).is(CardType::Enchantment) || g.chars(id).has_subtype(aura);
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !spared(id)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_non_aura_enchantments), ..oracle::TRANQUIL_DOMAIN };
