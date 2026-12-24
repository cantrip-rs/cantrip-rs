use cantrip_api::*;
use cantrip_mechanics::triggers::creature_you_control_deals_combat_damage_to_player_for_amount;
use cantrip_oracle as oracle;

/// "add that much {G}. Until end of turn, you don't lose this mana as steps and phases end" (CR 106.1, 106.4, 500.5): the amount is
/// the combat damage the creature dealt the player, the trigger's `data[0]`, and all of that green lasts until the end of the turn.
fn add_that_much_green_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana_until_end_of_turn(item.controller, Mana::G, item.data[0]);
    Ok(())
}

/// "Whenever a creature you control deals combat damage to a player" (CR 510.2, 603.2): one trigger for each creature, adding as
/// much green as that creature dealt. The trigger does not fire for damage to a planeswalker or for an opponent's creature.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_player_for_amount),
        add_that_much_green_until_end_of_turn,
        "Whenever a creature you control deals combat damage to a player, add that much {G}. Until end of turn, you don't lose this mana as steps and phases end.",
    )
    .produces_mana()],
    ..oracle::SAKIKO_MOTHER_OF_SUMMER
};
