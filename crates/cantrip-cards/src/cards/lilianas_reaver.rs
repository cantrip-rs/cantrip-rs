use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "that player discards a card and you create a tapped 2/2 black Zombie creature token" (CR 608.2c, 111.1): the damaged
/// player discards a card of their choice if they have one, and the token is created whether or not anything was discarded.
fn that_player_discards_a_card_and_you_create_a_tapped_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_discards_a_card(g, item)?;
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        that_player_discards_a_card_and_you_create_a_tapped_zombie,
        "Whenever this creature deals combat damage to a player, that player discards a card and you create a tapped 2/2 black Zombie creature token.",
    )],
    ..oracle::LILIANAS_REAVER
};
