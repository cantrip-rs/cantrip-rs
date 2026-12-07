use cantrip_api::*;
use cantrip_mechanics::mana::enters_tapped;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{T}: Add {W}{U}{B}{R}{G}." - one mana ability adding one of each colour as it is activated (CR 605.3b).
        mana_ability(
            TAP,
            add_each(&[Mana::W, Mana::U, Mana::B, Mana::R, Mana::G]),
            "{T}: Add {W}{U}{B}{R}{G}.",
        ),
    ],
    // "Timeless Lotus enters tapped."
    enters: Some(enters_tapped),
    ..oracle::TIMELESS_LOTUS
};
