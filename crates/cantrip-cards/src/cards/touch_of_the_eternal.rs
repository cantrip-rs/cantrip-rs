use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

/// Your life total becomes the number of permanents you control, counted as the ability resolves.
fn life_becomes_permanent_count(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.permanents_of(item.controller).len() as i32;
    g.set_life_total(item.controller, count);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        life_becomes_permanent_count,
        "At the beginning of your upkeep, count the number of permanents you control. Your life total becomes that number.",
    )],
    ..oracle::TOUCH_OF_THE_ETERNAL
};
