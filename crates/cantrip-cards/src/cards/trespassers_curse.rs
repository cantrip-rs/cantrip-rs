use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "That player loses 1 life and you gain 1 life" (CR 119.3): the player the trigger is about, the enchanted player, loses
/// 1 life, and the Curse's controller gains 1.
fn enchanted_player_loses_one_you_gain_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.lose_life(player, 1);
    g.gain_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, |q, source, event| triggers::permanent_enchanted_player_controls_enters(q, source, event, CardType::Creature)),
        enchanted_player_loses_one_you_gain_one,
        "Whenever a creature enchanted player controls enters, that player loses 1 life and you gain 1 life.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::TRESPASSERS_CURSE
};
