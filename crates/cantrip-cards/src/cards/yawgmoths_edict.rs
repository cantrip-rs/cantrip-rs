use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a white spell, that player loses 1 life and you gain 1 life" (CR 119.3): the shared
/// `effects::that_player_loses_life_you_gain_life` of 1, for the opponent who cast it (`triggers::an_opponent_casts_a_spell_of_color::<{ Color::White as u8 }>`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell_of_color::<{ Color::White as u8 }>),
        effects::that_player_loses_life_you_gain_life::<1>,
        "Whenever an opponent casts a white spell, that player loses 1 life and you gain 1 life.",
    )],
    ..oracle::YAWGMOTHS_EDICT
};
