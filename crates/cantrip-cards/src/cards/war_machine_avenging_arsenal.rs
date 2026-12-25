use cantrip_api::*;
use cantrip_mechanics::{effects, modified, triggers};
use cantrip_oracle as oracle;

/// "Attacking modified creatures you control gain double strike until end of turn" (CR 611.2c, 702.4, 700.9): the creatures this
/// creature's controller controls that are attacking and modified as the ability resolves; none that attack later.
fn attacking_modified_creatures_gain_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_where_gain(g, item, &[Keyword::DoubleStrike], |g, id| g.is_attacking(id) && modified::is_modified(g, id));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        attacking_modified_creatures_gain_double_strike,
        "Whenever War Machine attacks, attacking modified creatures you control gain double strike until end of turn.",
    )],
    ..oracle::WAR_MACHINE_AVENGING_ARSENAL
};
