use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "That player can't gain life for the rest of the game" (CR 119.7, 611.2a): the player the damage reached, still so after the
/// Lasher leaves the battlefield (ruling 2008-08-01).
fn that_player_cant_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    effects::cant_gain_life_for_the_rest_of_the_game(g, item, &[player]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage_to_a_player),
        that_player_cant_gain_life,
        "Whenever this creature deals damage to a player, that player can't gain life for the rest of the game.",
    )],
    ..oracle::STIGMA_LASHER
};
