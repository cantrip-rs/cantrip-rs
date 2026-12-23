use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, your life total becomes 15" (CR 119.5): gaining or losing the difference.
fn your_life_total_becomes_fifteen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.set_life_total(item.controller, 15);
    Ok(())
}

/// "This enchantment deals 15 damage to target creature an opponent controls and that creature deals damage equal to its power to
/// you" (CR 120.3, 608.2b, 608.2h). One instruction, so both are dealt at once, the creature's being by its power as the ability
/// resolves. With the creature gone or no longer an opponent's, neither is dealt. Nothing is dealt for a power of 0 or less (CR 120.8).
fn deals_fifteen_and_takes_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = g.chars(creature).power.unwrap_or(0).max(0) as u32;
    g.damage_together(&[(item.object, Target::Object(creature), 15), (creature, Target::Player(item.controller), power)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            your_life_total_becomes_fifteen,
            "When this enchantment enters, your life total becomes 15.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            deals_fifteen_and_takes_its_power,
            "At the beginning of your upkeep, this enchantment deals 15 damage to target creature an opponent controls and that creature deals damage equal to its power to you.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::FORM_OF_THE_DINOSAUR
};
