use cantrip_api::*;
use cantrip_mechanics::{domain, effects};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Each creature gets -X/-X until end of turn, where X is 1 plus the number of basic land types among lands you control." (CR 611.2c, 305.6).
fn each_creature_gets_minus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = domain::count(g, item.controller) as i32 + 1;
    effects::pump_all_creatures(g, item.object, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_creature_gets_minus_x), ..oracle::DRAG_TO_THE_BOTTOM };
