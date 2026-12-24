use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(sacrifice(5, cantrip_mechanics::targets::filters::artifact)), effects::take_an_extra_turn, "{T}, Sacrifice five artifacts: Take an extra turn after this one.")],
    ..oracle::TIME_SIEVE
};
