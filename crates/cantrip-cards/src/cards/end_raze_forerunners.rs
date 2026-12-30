use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, other creatures you control get +2/+2 and gain vigilance and trample until end of turn." (CR 611.2c,
/// 603.2): the creatures its controller controls as it resolves but this one, and none that enters later. Vigilance, trample and haste
/// are in the JSON.
fn rally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_other_creatures_you_control_and_gain(g, item, 2, 2, &[Keyword::Vigilance, Keyword::Trample]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        rally,
        "When this creature enters, other creatures you control get +2/+2 and gain vigilance and trample until end of turn.",
    )],
    ..oracle::END_RAZE_FORERUNNERS
};
