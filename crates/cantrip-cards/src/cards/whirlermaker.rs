use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}, {T}"),
        tokens::create_a_thopter,
        "{4}, {T}: Create a 1/1 colorless Thopter artifact creature token with flying.",
    )],
    ..oracle::WHIRLERMAKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
