use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all other enchantments" (CR 701.8a): every enchantment on the battlefield except the source of the ability, whoever
/// controls it, destroyed at once.
fn destroy_all_other_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Enchantment))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}{G}"), destroy_all_other_enchantments, "{1}{G}{G}: Destroy all other enchantments.")],
    ..oracle::TRANQUIL_GROVE
};
