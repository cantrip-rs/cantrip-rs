use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Green as u8 }>),
        effects::may_untap_this_if_tapped,
        "Whenever you cast a green spell, you may untap this creature.",
    )],
    ..oracle::NETTLE_SENTINEL
};
