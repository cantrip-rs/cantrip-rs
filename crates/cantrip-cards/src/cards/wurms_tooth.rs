use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_of_color::<{ Color::Green as u8 }>),
        effects::may_gain_1_life,
        "Whenever a player casts a green spell, you may gain 1 life.",
    )],
    ..oracle::WURMS_TOOTH
};
