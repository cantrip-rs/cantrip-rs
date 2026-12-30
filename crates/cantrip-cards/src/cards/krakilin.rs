use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate};
use cantrip_oracle as oracle;

// "This creature enters with X +1/+1 counters on it." (CR 614.1c, 122.6): X is the value paid for {X} as it was cast.
// "{1}{G}: Regenerate this creature." (CR 701.19a): the ability's source, if it remains the same permanent (CR 400.7).
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(cost("{1}{G}"), regenerate::this_effect, "{1}{G}: Regenerate this creature.")],
    ..oracle::KRAKILIN
};
