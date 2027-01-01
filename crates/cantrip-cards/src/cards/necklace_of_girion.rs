use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(
                EventMask(EventMask::SPELL_CAST.0 | EventMask::ZONE_CHANGE.0),
                triggers::you_cast_a_spell_of_color_or_a_subtype_you_control_enters::<{ Color::Green as u8 }, { lands::sub(Subtype::Forest) }>,
            ),
            effects::plus_one_counter_on_target,
            "Whenever you cast a green spell and whenever a Forest you control enters, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
    ],
    ..oracle::NECKLACE_OF_GIRION
};
