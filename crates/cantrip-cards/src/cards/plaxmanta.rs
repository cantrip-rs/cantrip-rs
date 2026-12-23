use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, spent};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Shroud]).0 }>,
            "When this creature enters, creatures you control gain shroud until end of turn. (They can't be the targets of spells or abilities.)",
        ),
        triggered(
            THIS_ENTERS,
            spent::sacrifice_this_unless_spent::<{ Mana::G as u8 }>,
            "When this creature enters, sacrifice it unless {G} was spent to cast it.",
        ),
    ],
    ..oracle::PLAXMANTA
};
