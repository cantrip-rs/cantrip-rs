use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "If your life total is less than your starting life total" (CR 603.4): asked as the ability triggers and again as it resolves.
fn your_life_total_is_less_than_your_starting_life_total(q: &dyn Query, asker: &Asker) -> bool {
    let you = q.state().player(asker.controller);
    you.life < you.starting_life
}

/// "It becomes equal to your starting life total" (CR 119.5): you gain the difference.
fn your_life_total_becomes_your_starting_life_total(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let starting = g.state().player(item.controller).starting_life;
    g.set_life_total(item.controller, starting);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        your_life_total_becomes_your_starting_life_total,
        "When this creature enters, if your life total is less than your starting life total, it becomes equal to your starting life total.",
    )
    .condition(your_life_total_is_less_than_your_starting_life_total)],
    ..oracle::RESOLUTE_ARCHANGEL
};
