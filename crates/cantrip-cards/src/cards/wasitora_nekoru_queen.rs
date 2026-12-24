use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_mechanics::{sacrifice_chosen, tokens};
use cantrip_oracle as oracle;

/// "That player sacrifices a creature of their choice. If the player can't, you create a 3/3 Cat Dragon token" (CR 701.21a, 111.1).
/// The token is made when no creature was sacrificed: the player controls none, or none they can sacrifice (CR 101.2).
fn damaged_player_sacrifices_a_creature_or_you_make_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature))?.is_empty() {
        tokens::create(g, item.controller, &tokens::CAT_DRAGON_3_3_BRG_FLYING, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        damaged_player_sacrifices_a_creature_or_you_make_a_dragon,
        "Whenever Wasitora deals combat damage to a player, that player sacrifices a creature of their choice. If the player can't, you create a 3/3 black, red, and green Cat Dragon creature token with flying.",
    )],
    ..oracle::WASITORA_NEKORU_QUEEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_DRAGON_3_3_BRG_FLYING];
