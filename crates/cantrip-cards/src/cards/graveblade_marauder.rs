use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "That player loses life equal to the number of creature cards in your graveyard" (CR 510.2, 119.3): the player this combat damage
/// was dealt to (the trigger's subject), losing as many as your graveyard holds creature cards as the trigger resolves.
fn that_player_loses_life_per_creature_card_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let lost = creature_cards_in_graveyard(g, item.controller) as i32;
    g.lose_life(player, lost);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        that_player_loses_life_per_creature_card_in_your_graveyard,
        "Whenever this creature deals combat damage to a player, that player loses life equal to the number of creature cards in your graveyard.",
    )],
    ..oracle::GRAVEBLADE_MARAUDER
};
