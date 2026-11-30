use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
                cost("{1}{W}").and(TAP),
                effects::put_first_target_on_top_of_library,
                "{1}{W}, {T}: Put target enchantment card from your graveyard on top of your library.",
            )
            .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::HALL_OF_HELIODS_GENEROSITY
};
