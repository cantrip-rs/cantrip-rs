use cantrip_api::*;
use cantrip_mechanics::{morph, triggers};
use cantrip_oracle as oracle;

/// "You lose that much life" (CR 120.3): the damage this creature was dealt, frozen by `.damage_amount()` on the trigger.
fn lose_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, item.matched_damage_amount() as i32);
    Ok(())
}

/// Morph {1}{B}{B} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{B}{B}")), "Morph {1}{B}{B}")],
    abilities: &[triggered(
        triggers::THIS_DEALT_DAMAGE,
        lose_that_much_life,
        "Whenever this creature is dealt damage, you lose that much life.",
    )
    .damage_amount()],
    ..oracle::THRASHING_MUDSPAWN
};
