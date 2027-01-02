use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// Reach is a core keyword. The trigger goes on the stack above the spell that caused it, so the Insect is there before
/// that spell resolves (the ruling), and countering the spell does not touch it (CR 603.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        tokens::create_insects::<1>,
        "Whenever an opponent casts a spell, create a 1/1 green Insect creature token.",
    )],
    ..oracle::DRAGONLAIR_SPIDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
