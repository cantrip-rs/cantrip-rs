use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{T}: Target Assembly-Worker creature gets +1/+1 until end of turn." (CR 602.2, 611.2a): the tap is the cost, and the target
/// may be any Assembly-Worker creature, this one included.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<1, 1>, "{T}: Target Assembly-Worker creature gets +1/+1 until end of turn.")
        .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::AssemblyWorker) }>)])],
    ..oracle::ASSEMBLY_WORKER
};
