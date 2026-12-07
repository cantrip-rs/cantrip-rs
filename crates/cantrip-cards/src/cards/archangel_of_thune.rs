use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you gain life, put a +1/+1 counter on each creature you control." It triggers once for each life gain event
/// (CR 603.2c), however much life it gains, and not for an opponent's gain; the counters go on the creatures you control as it
/// resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_GAIN_LIFE,
        effects::plus_one_counter_on_each_creature_you_control,
        "Whenever you gain life, put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::ARCHANGEL_OF_THUNE
};
