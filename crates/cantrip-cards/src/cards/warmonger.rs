use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        |g, item| effects::damage_each_creature_without_flying_and_each_player(g, item, 1),
        "{2}: This creature deals 1 damage to each creature without flying and each player. Any player may activate this ability.",
    )
    .any_player_may_activate()],
    ..oracle::WARMONGER
};
