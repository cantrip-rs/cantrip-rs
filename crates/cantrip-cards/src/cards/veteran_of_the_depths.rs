use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes tapped, you may put a +1/+1 counter on it." (CR 603.2, 122.1): the "may" is asked as the
/// ability resolves; the counter goes on the creature that became tapped.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_BECOMES_TAPPED,
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever this creature becomes tapped, you may put a +1/+1 counter on it.",
    )],
    ..oracle::VETERAN_OF_THE_DEPTHS
};
