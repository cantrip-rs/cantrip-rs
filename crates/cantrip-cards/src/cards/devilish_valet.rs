use cantrip_api::*;
use cantrip_mechanics::{double, triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

/// "Alliance \u{2014} Whenever another creature you control enters, double this creature's power until end of turn" (CR 701.10a,
/// 608.2h): the power it has as the ability resolves, added as +X/+0 until end of turn.
fn double_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    double::power(g, item.object, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        double_its_power,
        "Alliance \u{2014} Whenever another creature you control enters, double this creature's power until end of turn.",
    )],
    ..oracle::DEVILISH_VALET
};
