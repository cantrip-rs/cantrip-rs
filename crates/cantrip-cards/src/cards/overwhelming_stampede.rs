use cantrip_api::*;
use cantrip_mechanics::effects::pump_and_trample_creatures_you_control;
use cantrip_mechanics::greatest_power;
use cantrip_oracle as oracle;

/// "Until end of turn, creatures you control gain trample and get +X/+X, where X is the greatest power among creatures you
/// control." The creatures are the ones on the battlefield as this resolves and no creature that enters later (CR 611.2c); X
/// is worked out once, as it resolves (CR 608.2h, the ruling); with no creature it is 0, and a negative greatest power gives
/// +0/+0 (CR 107.1b).
fn pump_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_power::among_creatures_you_control(g, item.controller).max(0);
    pump_and_trample_creatures_you_control(g, item, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], pump_and_trample), ..oracle::OVERWHELMING_STAMPEDE };
