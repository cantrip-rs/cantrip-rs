use cantrip_api::*;
use cantrip_mechanics::{bolster, tapped_creatures_you_control, triggers};
use cantrip_oracle as oracle;

/// "Bolster X, where X is the number of tapped creatures you control": counted once, as the ability resolves (CR 608.2h). The
/// creature bolstered needn't be a tapped one.
fn bolster_the_tapped_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = tapped_creatures_you_control(g, item.controller) as i32;
    bolster::bolster(g, item.controller, item.object, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        bolster_the_tapped_creatures,
        "At the beginning of your end step, bolster X, where X is the number of tapped creatures you control.",
    )],
    ..oracle::DRAGONSCALE_GENERAL
};
