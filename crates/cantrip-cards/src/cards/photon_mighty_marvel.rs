use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "add that much mana of any one color. Until end of turn, you don't lose this mana as steps and phases end" (CR 106.1, 106.4,
/// 500.5): the number is the combat damage Photon dealt the player (the trigger's `damage_amount`), and the one color is chosen as the
/// ability resolves; all of it lasts until the end of the turn.
fn add_that_much_of_one_color_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = cantrip_mechanics::choose_color_for(g, item.controller, item.object, ColorUse::AddMana)?;
    g.add_mana_until_end_of_turn(item.controller, color.mana(), item.matched_damage_amount());
    Ok(())
}

/// Flying comes from the Oracle keywords (CR 702.9). The trigger listens for combat damage dealt to a player (CR 120.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        add_that_much_of_one_color_until_end_of_turn,
        "Whenever Photon deals combat damage to a player, add that much mana of any one color. Until end of turn, you don't lose this mana as steps and phases end.",
    )
    .damage_amount()
    .produces_mana()],
    ..oracle::PHOTON_MIGHTY_MARVEL
};
