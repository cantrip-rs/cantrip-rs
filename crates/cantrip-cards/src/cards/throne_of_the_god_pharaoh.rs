use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Each opponent loses life equal to the number of tapped creatures you control." (CR 608.2h, 119.3): counted as the
/// ability resolves (the ruling), all the opponents losing it together.
fn drain_by_tapped_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Creature))
        .count();
    g.each_opponent_loses_life(item.controller, tapped as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        drain_by_tapped_creatures,
        "At the beginning of your end step, each opponent loses life equal to the number of tapped creatures you control.",
    )],
    ..oracle::THRONE_OF_THE_GOD_PHARAOH
};
