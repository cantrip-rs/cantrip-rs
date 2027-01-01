use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "It gains double strike until end of turn" (CR 702.4b, 514.2): the creature that has the ability.
fn this_gains_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::DoubleStrike)
}

/// The ability is each commander's own, so "this creature" in it is the commander.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::THIS_ATTACKS,
        this_gains_double_strike,
        "Whenever this creature attacks, it gains double strike until end of turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever this creature attacks, it gains double strike until end of turn.\"",
    )],
    ..oracle::FLAMING_FIST
};
