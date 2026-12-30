use cantrip_api::*;
use cantrip_mechanics::ferocious;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        mana_ability(
            TAP,
            add_n(Mana::G, 2),
            "Ferocious \u{2014} {T}: Add {G}{G}. Activate only if you control a creature with power 4 or greater.",
        )
        .condition(ferocious::you_control_asked),
    ],
    ..oracle::WHISPERER_OF_THE_WILDS
};
