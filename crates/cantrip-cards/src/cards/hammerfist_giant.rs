use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        |g, item| effects::damage_each_creature_without_flying_and_each_player(g, item, 4),
        "{T}: This creature deals 4 damage to each creature without flying and each player.",
    )],
    ..oracle::HAMMERFIST_GIANT
};
