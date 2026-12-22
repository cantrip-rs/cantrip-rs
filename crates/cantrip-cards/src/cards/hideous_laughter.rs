use cantrip_api::*;
use cantrip_mechanics::effects::pump_all_creatures;
use cantrip_oracle as oracle;

/// "All creatures get -2/-2 until end of turn" (CR 611.2c): the creatures on the battlefield as it resolves, whoever controls
/// them.
fn all_creatures_get_minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_all_creatures(g, item.object, -2, -2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], all_creatures_get_minus_two), splice: Some(Splice::onto_arcane(cost("{3}{B}{B}"))), ..oracle::HIDEOUS_LAUGHTER };
