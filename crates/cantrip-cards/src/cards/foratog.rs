use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{G}, Sacrifice a Forest: This creature gets +2/+2 until end of turn." The sacrificed land must be a Forest (a land with the
/// Forest land type, CR 305.6); the mana is paid with the {G} (CR 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Forest) }>)),
        effects::this_gets::<2, 2>,
        "{G}, Sacrifice a Forest: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::FORATOG
};
