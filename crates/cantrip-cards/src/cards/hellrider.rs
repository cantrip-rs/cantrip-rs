use cantrip_api::*;
use cantrip_mechanics::{combat, triggers};
use cantrip_oracle as oracle;

/// "It deals 1 damage to the player or planeswalker it's attacking" for the creature that attacked (CR 508.5, 608.2h): the attacker's
/// target as it stands, or as it last was declared if it has left combat.
fn ping_attacked_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(attacker) = item.subject {
        let attacked = combat::attacked_target(g, attacker);
        combat::damage_the_player_or_planeswalker_attacked(g, item.object, attacked, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ATTACKS,
        ping_attacked_creature,
        "Whenever a creature you control attacks, this creature deals 1 damage to the player or planeswalker it's attacking.",
    )],
    ..oracle::HELLRIDER
};
