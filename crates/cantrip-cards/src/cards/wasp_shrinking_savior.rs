use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Up to one other target creature gets -3/-0 until your next turn. Then draw a card for each creature with power less than 0 on
/// the battlefield." (CR 611.2a, 608.2c, 121.1): the -3/-0 lasts until the controller's next turn begins, and does nothing if the
/// target is no longer legal (CR 608.2b). The draw counts the creatures with power below 0 after that, Wasp's own included, so a
/// target at 2 power (now -1) is counted and a power-0 creature is not.
fn weaken_then_draw_for_each_negative_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::Pump(-3, 0), Duration::UntilNextTurnOf(item.controller));
    }
    let negative = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).power.is_some_and(|p| p < 0)).count();
    g.draw(item.controller, negative as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        weaken_then_draw_for_each_negative_power,
        "Whenever Wasp attacks, up to one other target creature gets -3/-0 until your next turn. Then draw a card for each creature with power less than 0 on the battlefield.",
    )
    .targets(&[up_to_one(targets::other_creature_filter)])],
    ..oracle::WASP_SHRINKING_SAVIOR
};
