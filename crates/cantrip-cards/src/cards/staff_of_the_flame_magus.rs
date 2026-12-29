use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(
            EventMask(EventMask::SPELL_CAST.0 | EventMask::ZONE_CHANGE.0),
            triggers::you_cast_a_spell_of_color_or_a_subtype_you_control_enters::<{ Color::Red as u8 }, { lands::sub(Subtype::Mountain) }>,
        ),
        effects::gain_one_life,
        "Whenever you cast a red spell or a Mountain you control enters, you gain 1 life.",
    )],
    ..oracle::STAFF_OF_THE_FLAME_MAGUS
};
