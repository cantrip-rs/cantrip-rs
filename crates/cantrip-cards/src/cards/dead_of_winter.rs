use cantrip_api::*;
use cantrip_mechanics::{effects, snow};
use cantrip_oracle as oracle;

/// "All nonsnow creatures get -X/-X until end of turn, where X is the number of snow permanents you control" (CR 611.2c, 205.4g,
/// 608.2h): X is counted once, as the sorcery resolves; the creatures are those on the battlefield then, and a snow creature is
/// left alone (CR 205.4g). Dead of Winter itself is a sorcery, not a permanent, so it adds nothing to X.
fn nonsnow_creatures_get_minus_x_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = snow::permanents_you_control(g, item.controller);
    effects::pump_creatures_where(g, item.object, |g, id| !g.chars(id).supertypes.snow, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], nonsnow_creatures_get_minus_x_x), ..oracle::DEAD_OF_WINTER };
