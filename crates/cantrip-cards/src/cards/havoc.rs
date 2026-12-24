use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a white spell, they lose 2 life" (CR 119.3): the shared `effects::that_player_loses_life` of 2,
/// for the opponent who cast it (`triggers::an_opponent_casts_a_spell_of_color::<{ Color::White as u8 }>`, shared with Yawgmoth's
/// Edict). The colour is a word of this enchantment's own text (CR 612.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell_of_color::<{ Color::White as u8 }>),
        effects::that_player_loses_life::<2>,
        "Whenever an opponent casts a white spell, they lose 2 life.",
    )],
    ..oracle::HAVOC
};
