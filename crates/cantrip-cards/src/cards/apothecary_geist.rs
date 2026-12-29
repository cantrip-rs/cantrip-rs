use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "If you control another Spirit" (CR 603.4) is asked as the ability would trigger and again as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::gain_three_life, "When this creature enters, if you control another Spirit, you gain 3 life.")
        .condition(statics::you_control_another::<{ lands::sub(Subtype::Spirit) }>)],
    ..oracle::APOTHECARY_GEIST
};
