use cantrip_api::*;
use cantrip_mechanics::effects::pump_all_creatures;
use cantrip_oracle as oracle;

/// "All creatures get -2/-2 until end of turn." (CR 611.2c): the creatures on the battlefield as it resolves, whoever controls
/// them; a creature left with toughness 0 or less dies as a state-based action (CR 704.5f). Printed on Withering Curse and Toxic
/// Deluge as well.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_all_creatures(g, item.object, -2, -2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    madness: Some(mana("{2}{B}")),
    ..oracle::BITING_RAIN
};
