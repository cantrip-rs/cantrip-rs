use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you gain 2 life. Then creatures you control gain trample and get +X/+X until end of turn,
/// where X is the amount of life you gained this turn." The 2 life is gained first (CR 608.2c), then X is counted as the
/// ability resolves (CR 608.2h): all life gained this turn, the 2 included and any earlier gain counted too.
fn gain_two_then_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 2)?;
    let x = g.history().life_gained(item.controller) as i32;
    effects::pump_and_trample_creatures_you_control(g, item, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        gain_two_then_pump,
        "Whenever this creature attacks, you gain 2 life. Then creatures you control gain trample and get +X/+X until end of turn, where X is the amount of life you gained this turn.",
    )],
    ..oracle::BLOSSOMING_BOGBEAST
};
