use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, tap_for_power};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The cost is that of saddle (CR 702.171a): it may tap creatures that came under your control this turn (CR 302.6).
    abilities: &[ability(
        part(&tap_for_power::SADDLE, 10),
        effects::this_gets::<20, 20>,
        "Tap any number of untapped creatures you control other than this creature with total power 10 or greater: This creature gets +20/+20 until end of turn.",
    )],
    replacements: &[regenerate::THIS_IF_IT_WOULD_BE_DESTROYED],
    ..oracle::MOSSBRIDGE_TROLL
};
