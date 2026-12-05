use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." and "{T}: Add {C}{C}. Spend this mana only to cast colorless spells. Activate only if you control seven
/// or more lands." (CR 106.6): the restricted mana pays only for casting a spell colorless as it is on the stack (CR 105.2c,
/// 202.2) - an artifact, an Eldrazi, a devoid or face-down spell - never a colored spell nor an ability; with fewer than
/// seven lands its controller controls, the ability can't be activated at all (CR 602.5).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_n(Mana::C, 2).only_for(ManaRestriction::COLORLESS_SPELLS),
            "{T}: Add {C}{C}. Spend this mana only to cast colorless spells. Activate only if you control seven or more lands.",
        )
        .condition(cantrip_mechanics::you_control_at_least_n_lands::<7>),
    ],
    ..oracle::SHRINE_OF_THE_FORSAKEN_GODS
};
