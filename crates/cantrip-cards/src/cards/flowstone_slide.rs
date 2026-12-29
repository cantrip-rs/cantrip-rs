use cantrip_api::*;
use cantrip_mechanics::effects::pump_all_creatures;
use cantrip_oracle as oracle;

/// "All creatures get +X/-X until end of turn." X is the value announced as the spell was cast, so it is read from the
/// stack item, not from the board.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x as i32;
    pump_all_creatures(g, item.object, x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FLOWSTONE_SLIDE };
