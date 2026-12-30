use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a Hero spell, draw a card." (CR 603.2, 601.2i): a spell you cast that has the Hero subtype, a creature
/// spell among them, judged as it is cast. A Hero spell an opponent casts does not count.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Hero) }>),
        effects::draw_a_card,
        "Whenever you cast a Hero spell, draw a card.",
    )],
    ..oracle::JARVIS_EARTHS_MIGHTIEST_BUTLER
};
