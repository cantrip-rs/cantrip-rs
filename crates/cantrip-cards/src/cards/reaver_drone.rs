use cantrip_api::*;
use cantrip_mechanics::{devoid, statics, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you lose 1 life unless you control another colorless creature" (CR 603.2, 608.2c, 119.3):
/// the controller is asked nothing; the life is lost on resolution unless, as it resolves, the controller controls another
/// colorless creature (`statics::you_control_another_colorless_creature`, this creature not counted).
fn lose_1_life_unless_another_colorless_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = g.item_asker(item, item.controller);
    if !statics::you_control_another_colorless_creature(&*g, &asker) {
        g.lose_life(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        lose_1_life_unless_another_colorless_creature,
        "At the beginning of your upkeep, you lose 1 life unless you control another colorless creature.",
    )],
    ..oracle::REAVER_DRONE
};
