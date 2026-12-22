use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{R}, Sacrifice this creature: Add {R}{R}{R}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            cost("{R}").and(SACRIFICE_THIS),
            add_n(Mana::R, 3),
            "{R}, Sacrifice this creature: Add {R}{R}{R}.",
        ),
    ],
    ..oracle::SATYR_HEDONIST
};
