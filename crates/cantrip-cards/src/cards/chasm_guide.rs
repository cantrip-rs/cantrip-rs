use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers::this_or_another_of_subtype_you_control_enters};
use cantrip_oracle as oracle;

/// "Rally — Whenever this creature or another Ally you control enters, creatures you control gain haste until end of turn."
/// (CR 207.2c, 603.6a, 611.2c): the creatures you control as it resolves; the word Ally is read through this card's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
        "Rally \u{2014} Whenever this creature or another Ally you control enters, creatures you control gain haste until end of turn.",
    )],
    ..oracle::CHASM_GUIDE
};
