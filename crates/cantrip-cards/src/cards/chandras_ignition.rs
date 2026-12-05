use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to each other creature and each opponent." The creature is the
/// source of the damage, not the spell (the 2025-02-07 ruling; CR 120.2b, 608.2h), so its own abilities (lifelink, deathtouch,
/// infect) and colors count, and protection is checked against it (CR 120.3). Its power is read as the spell resolves (the
/// ruling, CR 608.2h), a power of 0 or less dealing none (CR 107.1b, 120.8). Every other creature on the battlefield, whoever controls
/// it, and every opponent of the spell's controller is dealt that much in one damage event (CR 120.4, 603.2c). With the target
/// illegal as the spell resolves, it does nothing (the ruling, CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = fight::damage_equal_to_power(g, creature);
    let mut hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != creature && g.chars(id).is(CardType::Creature))
        .map(|id| (creature, Target::Object(id), power))
        .collect();
    hits.extend(g.state().opponents(item.controller).map(|p| (creature, Target::Player(p), power)));
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], effect), ..oracle::CHANDRAS_IGNITION };
