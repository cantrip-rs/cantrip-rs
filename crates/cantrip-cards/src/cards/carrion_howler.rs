use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Pay 1 life: This creature gets +2/-1 until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(1), effects::this_gets::<2, -1>, "Pay 1 life: This creature gets +2/-1 until end of turn.")],
    ..oracle::CARRION_HOWLER
};
