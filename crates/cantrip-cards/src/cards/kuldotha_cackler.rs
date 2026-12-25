use cantrip_api::*;
use cantrip_mechanics::{pump, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of permanents you control with oil
/// counters on them" (CR 508.1m, 608.2h): X is counted as the ability resolves, a permanent with several oil counters counting once.
fn plus_x_power_where_x_is_permanents_with_oil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.permanents_of(item.controller).into_iter().filter(|&id| g.obj(id).counters(CounterKind::Oil) > 0).count() as i32;
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        plus_x_power_where_x_is_permanents_with_oil,
        "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of permanents you control with oil counters on them.",
    )],
    ..oracle::KULDOTHA_CACKLER
};
