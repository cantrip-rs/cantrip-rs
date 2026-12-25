use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_about_it),
        effects::this_gets::<-1, -1>,
        "Whenever a player casts a spell, this creature gets -1/-1 until end of turn.",
    )],
    ..oracle::BLIND_CREEPER
};
