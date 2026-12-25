use cantrip_api::*;
use cantrip_mechanics::{combat, rampage};
use cantrip_oracle as oracle;

/// "It deals 1 damage to the player or planeswalker it's attacking" (CR 508.5): read as it resolves, from the creature's attack.
fn ping_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacked = combat::attacked_target(g, item.object);
    combat::damage_the_player_or_planeswalker_attacked(g, item.object, attacked, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        ping_attacked,
        "Whenever this creature becomes blocked, it deals 1 damage to the player or planeswalker it's attacking.",
    )],
    ..oracle::RAKDOS_ROUSTABOUT
};
