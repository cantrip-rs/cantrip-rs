use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(
            EventMask::ZONE_CHANGE,
            triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Phyrexian) }>,
        ),
        tokens::incubate_n::<2>,
        "Whenever this creature or another Phyrexian you control enters, incubate 2.",
    )],
    ..oracle::ESSENCE_OF_ORTHODOXY
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
