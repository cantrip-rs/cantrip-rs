use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{G}{G}"),
        |g, item| effects::damage_each_creature_with_flying(g, item, item.x),
        "{X}{G}{G}: This creature deals X damage to each creature with flying.",
    )],
    ..oracle::SILKLASH_SPIDER
};
