use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{U}"), effects::venture_into_the_dungeon, "{4}{U}: Venture into the dungeon. Activate only as a sorcery.").sorcery_speed()],
    ..oracle::SECRET_DOOR
};
