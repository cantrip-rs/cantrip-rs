use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(1), regenerate::this_effect, "Pay 1 life: Regenerate this creature.")],
    ..oracle::MISCHIEVOUS_POLTERGEIST
};
