use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(sacrifice(2, targets::filters::land)),
        effects::draw_n_then_discard_one_of_them::<3>,
        "{T}, Sacrifice two lands: Draw three cards, then discard one of them.",
    )],
    ..oracle::SOLDEVI_SAGE
};
