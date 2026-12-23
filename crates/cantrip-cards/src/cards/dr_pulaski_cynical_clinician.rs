use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::seek_out::seek_out;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[seek_out(effects::gain_life_amount::<4>, &[], "Seek out — Whenever you draw your second card each turn, you gain 4 life.")],
    ..oracle::DR_PULASKI_CYNICAL_CLINICIAN
};
