use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W/B}"),
        effects::this_gains_lifelink,
        "{1}{W/B}: This creature gains lifelink until end of turn.",
    )],
    ..oracle::OBSCURA_INITIATE
};
