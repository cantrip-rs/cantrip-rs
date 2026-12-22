use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Double strike",
    ],
    abilities: &[
        ability(cost("{B}{G}"), effects::this_gets::<1, 1>, "{B}{G}: This creature gets +1/+1 until end of turn. Activate only once each turn.").once_each_turn(),
    ],
    ..oracle::VIASHINO_SLAUGHTERMASTER
};
