use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. Target player sacrifices a creature of their choice." The creature
/// card is the first target and the player the second. Each half resolves on its own target's legality (CR 608.2b).
fn return_then_second_target_player_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    let Some(player) = targets::player(g, item, 1) else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature)).map(drop)
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD, targets::PLAYER],
        return_then_second_target_player_sacrifices_a_creature,
    ),
    ..oracle::GRAVE_EXCHANGE
};
