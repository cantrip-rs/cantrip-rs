use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}"), effects::this_loses_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>, "{3}: This creature loses trample until end of turn. Any player may activate this ability.")
        .any_player_may_activate()],
    ..oracle::VINTARA_ELEPHANT
};
