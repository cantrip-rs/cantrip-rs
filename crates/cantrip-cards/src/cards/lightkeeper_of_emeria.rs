use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 2 life for each time it was kicked" (CR 702.33d, 119.3): once for each multikicker {W} paid
/// as it was cast.
fn gain_two_for_each_kick(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = g.obj(item.object).kicked as i32;
    g.gain_life(item.controller, 2 * times);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{W}")),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_two_for_each_kick,
        "When this creature enters, you gain 2 life for each time it was kicked.",
    )],
    ..oracle::LIGHTKEEPER_OF_EMERIA
};
