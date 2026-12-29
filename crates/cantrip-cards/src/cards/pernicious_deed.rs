use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy each artifact, creature, and enchantment with mana value X or less." (CR 107.3, 202.3, 701.8): all at once; a
/// token that copies nothing has mana value 0, and X in a permanent's cost counts as 0 (CR 202.3e, the rulings).
fn destroy_each_up_to_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            (chars.is(CardType::Artifact) || chars.is(CardType::Creature) || chars.is(CardType::Enchantment)) && g.mana_value(id) <= item.x
        })
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(SACRIFICE_THIS),
        destroy_each_up_to_x,
        "{X}, Sacrifice this enchantment: Destroy each artifact, creature, and enchantment with mana value X or less.",
    )],
    ..oracle::PERNICIOUS_DEED
};
