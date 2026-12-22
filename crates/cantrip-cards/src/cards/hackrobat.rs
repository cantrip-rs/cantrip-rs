use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::effects::this_gains_deathtouch;
use cantrip_mechanics::spectacle;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[
        spectacle::way(mana("{B}{R}"), "Spectacle {B}{R}"),
    ],
    abilities: &[
        ability(cost("{B}"), this_gains_deathtouch, "{B}: This creature gains deathtouch until end of turn."),
        ability(
            cost("{R}"),
            effects::this_gets::<2, -2>,
            "{R}: This creature gets +2/-2 until end of turn.",
        ),
    ],
    ..oracle::HACKROBAT
};
