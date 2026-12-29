use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all enchantments. You gain 2 life for each enchantment destroyed this way." (CR 701.8a, 119.3): the enchantments on the
/// battlefield as the spell resolves, whoever controls them, and the life for those that really were destroyed.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let enchantments: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Enchantment)).collect();
    effects::destroy_all_and_gain_life_for_each_destroyed(g, item.controller, &enchantments, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MULTANIS_DECREE };
