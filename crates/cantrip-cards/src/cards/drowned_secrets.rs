use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a blue spell, target player mills two cards." (CR 603.2, 701.17a, 115.1): the trigger is for a blue spell you cast,
/// and the target is chosen as it goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
        effects::target_player_mills::<2>, "Whenever you cast a blue spell, target player mills two cards.")
        .targets(&[targets::PLAYER])],
    ..oracle::DROWNED_SECRETS
};
