use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::{self, filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        // X is the number of cards exiled as the cost is paid, zero allowed (CR 107.3a, 602.2b).
        TAP.and(measured(&pay::chosen::EXILE_FROM_GRAVEYARD, filters::any)),
        effects::target_creature_gets_x_times::<-1, -1>,
        "{T}, Exile any number of cards from your graveyard: Target creature gets -X/-X until end of turn, where X is the number of cards exiled this way.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::PAINBRINGER
};
