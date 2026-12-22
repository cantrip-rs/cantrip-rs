use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Tundra Fumarole deals 4 damage to target creature or planeswalker. Add {C} for each {S} spent to cast this spell. Until end
/// of turn, you don't lose this mana as steps and phases end." The snow mana is counted from the payment for this spell, as it
/// was produced (CR 106.3, 601.2h, 107.4h; `History::mana_from_spent_to_cast`), not what its sources are now, and the colorless
/// mana added this way stays in the pool until the turn ends (CR 106.4, 514.2). Nothing is added if the spell doesn't resolve.
fn damage_and_add_colorless_for_snow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let snow = g.history().mana_from_spent_to_cast(item.object, SourceKind::Snow);
    cantrip_mechanics::damage_target(g, item, 0, 4);
    g.add_mana_until_end_of_turn(item.controller, Mana::C, snow);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], damage_and_add_colorless_for_snow),
    ..oracle::TUNDRA_FUMAROLE
};
