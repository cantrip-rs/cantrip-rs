use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

/// "{R}, Sacrifice an artifact: This creature gets +3/+0 until end of turn." (CR 602.2, 118.3, 611.2a): the mana and the sacrifice
/// are both paid as the cost, and the effect pumps only this creature, so it needs no target.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(sacrifice(1, filters::artifact)),
        effects::this_gets::<3, 0>,
        "{R}, Sacrifice an artifact: This creature gets +3/+0 until end of turn.",
    )],
    ..oracle::FERROVORE
};
