use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering};
use cantrip_oracle as oracle;

/// "Sacrifice a Beast: You gain 4 life." (CR 119.3, 701.21a): any permanent with the type, one that is no creature too (CR 109.2),
/// and the Baloth itself while it is one.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, offering::of_subtype::<{ lands::sub(Subtype::Beast) }>),
        effects::gain_life_amount::<4>,
        "Sacrifice a Beast: You gain 4 life.",
    )],
    ..oracle::RAVENOUS_BALOTH
};
