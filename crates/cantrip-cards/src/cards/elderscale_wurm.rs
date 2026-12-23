use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers};
use cantrip_oracle as oracle;

/// "If your life total is less than 7" (CR 603.4): asked as the ability triggers and again as it resolves.
fn your_life_total_is_less_than_7(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life < 7
}

/// "Your life total becomes 7" (CR 119.5): you gain the difference.
fn your_life_total_becomes_7(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.set_life_total(item.controller, 7);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        your_life_total_becomes_7,
        "When this creature enters, if your life total is less than 7, your life total becomes 7.",
    )
    .condition(your_life_total_is_less_than_7)],
    // "As long as you have 7 or more life" is asked by `damage_would_reduce_your_life_below` itself: a player below 7 is dealt damage
    // as normal, and a loss of life that is not damage is not replaced (the rulings).
    replacements: &[replacement(
        ReplacementKind::LifeChange,
        replacements::damage_would_reduce_your_life_below::<7>,
        replacements::reduces_your_life_to::<7>,
        "damage reduces your life total to 7 instead",
    )],
    ..oracle::ELDERSCALE_WURM
};
