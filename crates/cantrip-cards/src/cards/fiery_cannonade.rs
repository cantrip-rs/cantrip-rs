use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Fiery Cannonade deals 2 damage to each non-Pirate creature." Every creature on the battlefield that is not a Pirate as the
/// spell resolves (CR 608.2c), dealt at once (CR 120.2). "Pirate" is a word of the spell's text, read through its words (CR 612).
fn fiery_cannonade(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let pirate = g.words(item.object).subtype(Subtype::Pirate);
    effects::damage_each_creature_not_of_subtype(g, item, pirate, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], fiery_cannonade),
    ..oracle::FIERY_CANNONADE
};
