use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control get +1/+1 until end of turn. If this spell was kicked, those creatures get +2/+1 until end of turn
/// instead." Only the creatures on the battlefield as it resolves (CR 611.2c).
fn dauntless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = if item.kicked > 0 { 2 } else { 1 };
    effects::pump_creatures_you_control(g, item, power, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{W}")),
    spell: spell(&[], dauntless),
    ..oracle::DAUNTLESS_UNITY
};
