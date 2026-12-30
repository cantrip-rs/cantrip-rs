use cantrip_api::*;
use cantrip_mechanics::triggers::this_or_another_of_subtype_you_control_enters;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Flying, Keyword::Vigilance]).0 }>,
        "Whenever Appa or another Ally you control enters, creatures you control get +1/+1 and gain flying and vigilance until end of turn.",
    )],
    ..oracle::APPA_THE_VIGILANT
};
