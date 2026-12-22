use cantrip_api::*;
use cantrip_mechanics::{dash, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "You lose 2 life" (CR 119.3): losing life is not a cost, so it happens whatever the life total is.
fn lose_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, lose_two_life, "At the beginning of your upkeep, you lose 2 life.")],
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{2}{B}{B}"), "Dash {2}{B}{B}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::PITILESS_HORDE
};
