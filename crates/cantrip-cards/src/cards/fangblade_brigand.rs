use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// The nightbound face. Daybound and nightbound are the core's, read from the card's JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{R}"),
            effects::this_gets_and_gains_first_strike::<1, 0>,
            "{1}{R}: This creature gets +1/+0 and gains first strike until end of turn.",
        ),
        ability(
            cost("{4}{R}"),
            effects::creatures_you_control_get::<2, 0>,
            "{4}{R}: Creatures you control get +2/+0 until end of turn.",
        ),
    ],
    ..oracle::FANGBLADE_EVISCERATOR
};

/// The daybound face. Daybound and nightbound are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}"),
        effects::this_gets_and_gains_first_strike::<1, 0>,
        "{1}{R}: This creature gets +1/+0 and gains first strike until end of turn.",
    )],
    back: Some(&BACK),
    ..oracle::FANGBLADE_BRIGAND
};
