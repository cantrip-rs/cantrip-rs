use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}{R}{R}"), regenerate::this_effect, "{R}{R}{R}: Regenerate Eron.")],
    ..oracle::ERON_THE_RELENTLESS
};
