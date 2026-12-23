use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}"),
        effects::damage_each_creature_and_player::<1>,
        "{B}: This creature deals 1 damage to each creature and each player.",
    )],
    ..oracle::THRASHING_WUMPUS
};
