use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice a land: Destroy target land." The sacrifice is a cost (CR 602.2, 118.3), and the target is chosen
/// first (CR 601.2c). A land sacrificed as the cost is no longer on the battlefield, so if it is also the target it is an
/// illegal target and nothing is destroyed (CR 608.2b, 701.8a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(Cost::sacrifice(1, targets::filters::land)), effects::destroy_first_target, "{T}, Sacrifice a land: Destroy target land.")
            .targets(&[targets::LAND]),
    ],
    ..oracle::ARMY_ANTS
};
