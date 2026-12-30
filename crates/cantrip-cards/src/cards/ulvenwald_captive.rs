use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_n(Mana::C, 2), "{T}: Add {C}{C}.")],
    ..oracle::ULVENWALD_ABOMINATION
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        ability(cost("{5}{G}{G}"), effects::transform_self, "{5}{G}{G}: Transform this creature."),
    ],
    back: Some(&BACK),
    ..oracle::ULVENWALD_CAPTIVE
};
