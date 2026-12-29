use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers::YOU_GAIN_LIFE};
use cantrip_oracle as oracle;

/// "Whenever you gain life, put a +1/+1 counter on each Villain you control." (CR 122.1): the Villains you control as the
/// ability resolves, this creature included when it is one.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_GAIN_LIFE,
        effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Villain) }>,
        "Whenever you gain life, put a +1/+1 counter on each Villain you control.",
    )],
    ..oracle::CITIZEN_V_HELMUT_ZEMO
};
