use cantrip_api::*;
use cantrip_mechanics::triggers::{DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, THIS_ENTERS};
use cantrip_mechanics::{effects, hand, select};
use cantrip_oracle as oracle;

/// "Look at that player's hand and choose a card from it. The player discards that card" (CR 608.2d, 701.9a, 701.20e): the player dealt
/// the damage is the trigger's subject; only the Specter's controller sees the hand, which is not revealed.
fn look_at_their_hand_and_choose_the_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    hand::look_at_hand_and_discard_chosen(g, item, player, select::CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_a_creature_of_either_color_you_control::<{ Color::Blue as u8 }, { Color::Black as u8 }>,
            "When this creature enters, return a blue or black creature you control to its owner's hand.",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            look_at_their_hand_and_choose_the_discard,
            "Whenever this creature deals combat damage to a player, look at that player's hand and choose a card from it. The player discards that card.",
        ),
    ],
    ..oracle::DOOMSDAY_SPECTER
};
