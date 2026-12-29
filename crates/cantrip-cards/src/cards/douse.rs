use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{U}: Counter target red spell." (CR 602.2, 115.1a): an activated ability of the enchantment, whose target is a red spell.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{U}"), effects::counter_first_target, "{1}{U}: Counter target red spell.")
            .targets(&[targets::spell_of_either_color::<{ Color::Red as u8 }, { Color::Red as u8 }>()]),
    ],
    ..oracle::DOUSE
};
