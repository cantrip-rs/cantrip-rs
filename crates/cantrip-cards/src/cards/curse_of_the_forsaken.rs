use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature attacks enchanted player, its controller gains 1 life." (CR 506.2, 119.3): the attacking creature is the
/// trigger's subject, one trigger for each attacker. Its controller is read as it last was if it has left (CR 608.2h).
fn attackers_controller_gains_one_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(attacker) = item.subject.object() {
        let controller = g.controller(attacker);
        g.gain_life(controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYER_ATTACKED,
        attackers_controller_gains_one_life,
        "Whenever a creature attacks enchanted player, its controller gains 1 life.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_THE_FORSAKEN
};
