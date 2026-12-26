use cantrip_api::*;
use cantrip_mechanics::{effects, flanking, targets, triggers::THIS_ATTACKS_SUBJECT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        // "Whenever Sidar Jabari attacks, tap target creature defending player controls." (CR 508.1, 603.2, 115.1)
        triggered(
            THIS_ATTACKS_SUBJECT,
            effects::tap_targets,
            "Whenever Sidar Jabari attacks, tap target creature defending player controls.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
    ],
    ..oracle::SIDAR_JABARI
};
