use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_of_color::<{ Color::Blue as u8 }>),
        effects::this_gets::<2, 2>,
        "Whenever a player casts a blue spell, this creature gets +2/+2 until end of turn.",
    )],
    ..oracle::GLADE_GNARR
};
