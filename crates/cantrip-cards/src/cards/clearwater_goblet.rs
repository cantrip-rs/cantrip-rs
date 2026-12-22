use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{sunburst, triggers};
use cantrip_oracle as oracle;

const GAIN_LIFE: Question =
    Question::new("GainLife", "gain life equal to the number of charge counters on it?", "One life for each charge counter", "Gain life", "Don't gain life");

/// "At the beginning of your upkeep, you may gain life equal to the number of charge counters on this artifact." (CR 503.1a, 119.3): the
/// counters it has as the ability resolves, or had as it left the battlefield (CR 608.2h).
fn may_gain_life_per_charge_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&GAIN_LIFE))? {
        let counters = g.obj(item.object).counters(CounterKind::Charge);
        g.gain_life(item.controller, counters);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_gain_life_per_charge_counter,
        "At the beginning of your upkeep, you may gain life equal to the number of charge counters on this artifact.",
    )],
    ..oracle::CLEARWATER_GOBLET
};
