use cantrip_api::*;
use cantrip_mechanics::{effects, lands_you_control};
use cantrip_oracle as oracle;

/// "You gain 1 life for each land you control." (CR 119.3, 608.2c): the lands are counted as the spell resolves.
fn gain_1_life_for_each_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = lands_you_control(g, item.controller) as i32;
    effects::gain_life(g, item, lands)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_1_life_for_each_land),
    ..oracle::BOUNTIFUL_HARVEST
};
