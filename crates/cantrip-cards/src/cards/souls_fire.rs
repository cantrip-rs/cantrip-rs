use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to any target." (CR 120.3, 609.7, 608.2b): the creature is the
/// source, its power read as the spell resolves; it may be the other target itself. With either target illegal no damage is
/// dealt (the ruling).
fn creature_deals_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if g.target_legal(item, 1) {
        let power = fight::damage_equal_to_power(g, creature);
        g.damage(creature, item.target(1), power);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_YOU_CONTROL.labelled("Creature you control to deal the damage"), targets::ANY.labelled("Target to be dealt damage equal to that creature's power")],
        creature_deals_its_power,
    ),
    ..oracle::SOULS_FIRE
};
