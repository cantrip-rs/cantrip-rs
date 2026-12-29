use cantrip_api::*;
use cantrip_mechanics::{domain, effects};
use cantrip_oracle as oracle;

/// "All creatures get -1/-1 until end of turn for each basic land type among lands you control." (CR 611.2c, 305.6).
fn all_creatures_get_minus_one_per_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as i32;
    effects::pump_all_creatures(g, item.object, -n, -n);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], all_creatures_get_minus_one_per_type), ..oracle::PLANAR_DESPAIR };
