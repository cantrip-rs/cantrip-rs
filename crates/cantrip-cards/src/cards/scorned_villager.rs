use cantrip_api::*;
use cantrip_mechanics::werewolves;
use cantrip_oracle as oracle;

/// Vigilance is a core keyword.
pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_n(Mana::G, 2), "{T}: Add {G}{G}."),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::MOONSCARRED_WEREWOLF
};

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}."), werewolves::TRANSFORM_AFTER_NO_SPELLS],
    back: Some(&BACK),
    ..oracle::SCORNED_VILLAGER
};
