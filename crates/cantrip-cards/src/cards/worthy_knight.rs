use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a Knight spell, create a 1/1 white Human creature token." (CR 603.2, 111.1): the trigger is judged on the stack
/// for spells you cast (CR 603.2), so a Knight spell that is countered still makes the token.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Knight) }>),
        tokens::create_humans::<1>,
        "Whenever you cast a Knight spell, create a 1/1 white Human creature token.",
    )],
    ..oracle::WORTHY_KNIGHT
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
