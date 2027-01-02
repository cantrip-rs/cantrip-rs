use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Pay 1 life: This creature gets +1/+1 until end of turn." (CR 119.4, 613.4c): defender is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(1), effects::this_gets::<1, 1>, "Pay 1 life: This creature gets +1/+1 until end of turn.")],
    ..oracle::WALL_OF_BLOOD
};
