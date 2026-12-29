use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Breath Weapon deals 2 damage to each non-Dragon creature." Every creature on the battlefield that is not a Dragon as the
/// spell resolves (CR 608.2c), dealt at once (CR 120.2). "Dragon" is a word of the spell's text, read through its words (CR 612).
fn breath_weapon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    effects::damage_each_creature_not_of_subtype(g, item, dragon, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], breath_weapon),
    ..oracle::BREATH_WEAPON
};
