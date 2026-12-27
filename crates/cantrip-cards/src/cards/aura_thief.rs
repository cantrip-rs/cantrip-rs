use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "You gain control of all enchantments" (CR 611.2c, 613.1b): every enchantment on the battlefield as the ability resolves, at once
/// and with no end. An Aura stays attached to what it enchants.
fn steal_enchantments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let enchantments: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Enchantment)).collect();
    g.gain_control_of_all(item.object, &enchantments, item.controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, steal_enchantments, "When this creature dies, you gain control of all enchantments.")],
    ..oracle::AURA_THIEF
};
