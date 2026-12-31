use cantrip_api::*;
use cantrip_mechanics::{same_name, targets};
use cantrip_oracle as oracle;

/// "Destroy target enchantment and all other enchantments with the same name as that enchantment." (CR 115.1, 701.8a, 201.2a): the
/// target and every other enchantment that shares a name with it as the spell resolves, whoever controls them, go at once.
fn destroy_target_and_its_namesakes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let mut doomed = vec![target];
    for &id in g.state().battlefield() {
        if id != target && g.chars(id).is(CardType::Enchantment) && same_name(g, target, id) {
            doomed.push(id);
        }
    }
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ENCHANTMENT], destroy_target_and_its_namesakes),
    ..oracle::ECHOING_CALM
};
