use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::incubate_n::<3>,
            "When this enchantment enters, incubate 3.",
        ),
        triggered(
            when_asked(
                EventMask::ZONE_CHANGE,
                triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Phyrexian) }>,
            ),
            |g, item| effects::surveil(g, item, 1),
            "Whenever a Phyrexian you control dies, surveil 1.",
        ),
    ],
    ..oracle::GIFT_OF_COMPLEATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
