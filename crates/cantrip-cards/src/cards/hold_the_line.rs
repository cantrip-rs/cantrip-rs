use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Blocking creatures get +7/+7 until end of turn." (CR 608.2, 611.2a).
fn blocking_creatures_get_plus_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::blocking_creatures_get(g, item.object, 7, 7);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], blocking_creatures_get_plus_seven),
    ..oracle::HOLD_THE_LINE
};
