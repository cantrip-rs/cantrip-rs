use cantrip_api::*;
use cantrip_mechanics::{combat, triggers};
use cantrip_oracle as oracle;

/// "It deals 1 damage to the player or planeswalker it's attacking" (CR 508.5): the defender it attacks, carried by the trigger.
fn ping_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    combat::damage_the_player_or_planeswalker_attacked(g, item.object, item.subject, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_DEFENDER,
        ping_attacked,
        "Whenever this creature attacks, it deals 1 damage to the player or planeswalker it's attacking.",
    )],
    ..oracle::SCORCH_SPITTER
};
