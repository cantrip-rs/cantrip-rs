use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 2 life. Each creature gets -X/-X until end of turn, where X is the amount of life you gained this turn." X is read from
/// the event history after the 2 life is gained (CR 608.2h, 119.3), so it counts every life gain this turn, not only this spell's.
fn gain_two_then_shrink_every_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 2);
    g.end_sentence();
    let x = g.history().life_gained(item.controller) as i32;
    effects::pump_all_creatures(g, item.object, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_two_then_shrink_every_creature),
    ..oracle::ESSENCE_PULSE
};
