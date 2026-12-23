use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_n(Mana::C, 1), "{T}: Add {C}."),
        ability(cost("{3}").and(TAP), effects::venture_into_the_dungeon, "{3}, {T}: Venture into the dungeon. Activate only as a sorcery.").sorcery_speed(),
    ],
    ..oracle::DUNGEON_MAP
};
