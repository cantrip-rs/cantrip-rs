use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        |g, item| effects::damage_each_creature_with_flying(g, item, 1),
        "{T}: This creature deals 1 damage to each creature with flying.",
    )],
    ..oracle::SCATTERSHOT_ARCHER
};
