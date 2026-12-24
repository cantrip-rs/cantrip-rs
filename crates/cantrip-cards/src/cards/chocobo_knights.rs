use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOU_ATTACK};
use cantrip_oracle as oracle;

/// "Whenever you attack, creatures you control with counters on them gain double strike until end of turn": the creatures
/// you control as this resolves that have any counter on them, each gaining double strike.
fn creatures_with_counters_gain_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_where_gain(g, item, &[Keyword::DoubleStrike], |g: &dyn Game, id: ObjectId| g.obj(id).counters_in_all() > 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_ATTACK,
        creatures_with_counters_gain_double_strike,
        "Whenever you attack, creatures you control with counters on them gain double strike until end of turn.",
    )],
    ..oracle::CHOCOBO_KNIGHTS
};
