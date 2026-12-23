use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(4), regenerate::this_effect, "Pay 4 life: Regenerate this creature.")],
    ..oracle::MARROW_BATS
};
