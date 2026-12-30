use cantrip_api::*;
use cantrip_mechanics::{ascend, effects};
use cantrip_oracle as oracle;

/// "Ascend" then "All creatures get -2/-2 until end of turn. If you have the city's blessing, instead only creatures your
/// opponents control get -2/-2 until end of turn." (CR 702.131a, 608.2c, 611.2c): the blessing is given and then asked as this
/// resolves, and the creatures are those there then.
fn demise(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ascend::ascend(g, item) {
        effects::creatures_your_opponents_control_get::<-2, -2>(g, item)
    } else {
        effects::pump_all_creatures(g, item.object, -2, -2);
        Ok(())
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], demise), ..oracle::GOLDEN_DEMISE };
