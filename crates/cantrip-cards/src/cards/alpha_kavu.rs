use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{1}{G}: Target Kavu creature gets -1/+1 until end of turn." (CR 602.2, 611.2a): the target is any Kavu creature, whoever
/// controls it, this one included.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}"), effects::target_creature_gets::<-1, 1>, "{1}{G}: Target Kavu creature gets -1/+1 until end of turn.")
        .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Kavu) }>)])],
    ..oracle::ALPHA_KAVU
};
