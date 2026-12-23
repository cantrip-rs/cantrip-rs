use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "You gain 3 life. Then if you control a permanent with an oil counter on it, draw a card" (CR 119.3, 608.2c, 608.2h): the
/// condition is checked after the life is gained, on the battlefield as it is then.
fn gain_three_life_then_draw_if_you_control_a_permanent_with_an_oil_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 3);
    g.end_sentence();
    let controls_one = g.permanents_of(item.controller).into_iter().any(|id| g.obj(id).counters(CounterKind::Oil) > 0);
    if controls_one {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        gain_three_life_then_draw_if_you_control_a_permanent_with_an_oil_counter,
        "When this creature enters, you gain 3 life. Then if you control a permanent with an oil counter on it, draw a card.",
    )],
    ..oracle::OIL_GORGER_TROLL
};
