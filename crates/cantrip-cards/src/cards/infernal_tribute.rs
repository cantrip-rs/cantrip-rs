use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(sacrifice(1, targets::filters::nontoken_permanent)),
        effects::draw_a_card,
        "{2}, Sacrifice a nontoken permanent: Draw a card.",
    )],
    ..oracle::INFERNAL_TRIBUTE
};
