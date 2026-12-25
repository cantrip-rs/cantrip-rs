use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, select};
use cantrip_oracle as oracle;

/// "You may sacrifice another creature. If you do, this creature gains double strike until end of turn." (CR 608.2c-d, 701.21a,
/// 702.4a, 611.2a): the sacrifice is chosen as the ability resolves and may be declined; the double strike comes only if a creature
/// was actually sacrificed. Flying is the core's, read from the card's JSON.
fn sacrifice_to_gain_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::another_creature_permanents(select::up_to(1)))?.is_empty() {
        effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::DoubleStrike);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        sacrifice_to_gain_double_strike,
        "Whenever this creature attacks, you may sacrifice another creature. If you do, this creature gains double strike until end of turn.",
    )],
    ..oracle::RAGEFIRE_HELLKITE
};
