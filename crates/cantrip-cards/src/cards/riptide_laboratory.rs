use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." "{1}{U}, {T}: Return target Wizard you control to its owner's hand."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}{U}").and(TAP), effects::return_first_target_to_hand, "{1}{U}, {T}: Return target Wizard you control to its owner's hand.")
            .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Wizard) }>)]),
    ],
    ..oracle::RIPTIDE_LABORATORY
};
