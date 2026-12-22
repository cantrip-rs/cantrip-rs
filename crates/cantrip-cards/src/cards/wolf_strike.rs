use cantrip_api::*;
use cantrip_mechanics::{fight, night, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +2/+0 until end of turn if it's night. Then it deals damage equal to its power to target
/// creature you don't control." (CR 608.2c): the "if it's night" is read as the spell resolves, so by day the creature
/// gets no bonus and deals its ordinary power, and by night the damage is the power after the +2/+0 (the pump is done first).
/// The condition is the shared `night::it_is_night`.
fn wolf_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let bonus = if night::it_is_night(&*g) { 2 } else { 0 };
    fight::pump_first_target_then_it_bites_second(g, item, bonus, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], wolf_strike),
    ..oracle::WOLF_STRIKE
};
