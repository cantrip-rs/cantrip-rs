use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER};
use cantrip_oracle as oracle;

/// "Whenever a player casts a spell, that player discards a card" (CR 603.1, 701.9a): the caster the trigger is about chooses
/// and discards a card, whichever player cast the spell.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER,
        effects::that_player_discards_a_card,
        "Whenever a player casts a spell, that player discards a card.",
    )],
    ..oracle::OPPRESSION
};
