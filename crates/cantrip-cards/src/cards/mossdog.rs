use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes the target of a spell or ability an opponent controls, put a +1/+1 counter on this creature."
/// The trigger is put on the stack when the targeting spell is cast, so the counter lands before that spell resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_THE_TARGET_OF_AN_OPPONENTS_SPELL_OR_ABILITY,
        effects::plus_one_counter_on_this,
        "Whenever this creature becomes the target of a spell or ability an opponent controls, put a +1/+1 counter on this creature.",
    )],
    ..oracle::MOSSDOG
};
