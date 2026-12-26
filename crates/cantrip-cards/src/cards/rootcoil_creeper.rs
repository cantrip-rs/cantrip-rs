use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        mana_ability(
            TAP,
            add_any_color(2).only_for(ManaRestriction::SPELLS_FROM_YOUR_GRAVEYARD),
            "{T}: Add two mana of any one color. Spend this mana only to cast spells from your graveyard.",
        ),
        ability(
            cost("{G}{U}, {T}").and(EXILE_THIS),
            effects::return_first_target_to_hand,
            "{G}{U}, {T}, Exile this creature: Return target card with flashback you own from exile to your hand.",
        )
        .targets(&[targets::EXILED_CARD_WITH_FLASHBACK_YOU_OWN]),
    ],
    ..oracle::ROOTCOIL_CREEPER
};
