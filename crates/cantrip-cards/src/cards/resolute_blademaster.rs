use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// Rally (an ability word, CR 207.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike]).0 }>,
        "Rally \u{2014} Whenever this creature or another Ally you control enters, creatures you control gain double strike until end of turn.",
    )],
    ..oracle::RESOLUTE_BLADEMASTER
};
