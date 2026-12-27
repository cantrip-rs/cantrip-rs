use cantrip_api::*;
use cantrip_mechanics::{damage_target, escalate, targets, trample_until_end_of_turn};
use cantrip_oracle as oracle;

/// "Creatures target player controls gain trample until end of turn" (CR 611.2c, 702.19).
fn trample_for_target_player_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            trample_until_end_of_turn(g, item.object, creature);
        }
    });
    Ok(())
}

/// "Savage Alliance deals 2 damage to target creature" (CR 120.3).
fn two_damage_to_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 2);
    Ok(())
}

/// "Savage Alliance deals 1 damage to each creature target opponent controls" (CR 120.3): the creatures that opponent controls
/// as the spell resolves.
fn one_damage_to_each_creature_target_opponent_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(opponent)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .map(|id| (item.object, Target::Object(id), 1))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

/// Escalate (CR 702.120): {1} for each mode chosen beyond the first.
const MODES: &[ModeDef] = &[
    mode(trample_for_target_player_creatures, "Creatures target player controls gain trample until end of turn.")
        .targets(&[targets::PLAYER]),
    mode(two_damage_to_target_creature, "Savage Alliance deals 2 damage to target creature.").targets(&[targets::CREATURE]),
    mode(one_damage_to_each_creature_target_opponent_controls, "Savage Alliance deals 1 damage to each creature target opponent controls.")
        .targets(&[targets::OPPONENT]),
];

static MODAL: ModalDef = escalate::modal(MODES, Cost::mana(mana("{1}")));

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SAVAGE_ALLIANCE };
