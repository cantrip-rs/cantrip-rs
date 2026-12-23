use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, you_control_at_least_n_lands};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, if you control eight or more lands, creatures you control get +2/+2 until end of turn"
/// (CR 603.4, 611.2c): an intervening "if" checked as the trigger goes on the stack and as it resolves. The creatures are those
/// the controller controls as it resolves, this one among them.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::creatures_you_control_get::<2, 2>,
        "Whenever this creature attacks, if you control eight or more lands, creatures you control get +2/+2 until end of turn.",
    )
    .condition(you_control_at_least_n_lands::<8>)],
    ..oracle::KYOSHI_WARRIOR_EXEMPLARS
};
