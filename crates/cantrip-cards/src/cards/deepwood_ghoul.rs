use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(2), regenerate::this_effect, "Pay 2 life: Regenerate this creature.")],
    ..oracle::DEEPWOOD_GHOUL
};
