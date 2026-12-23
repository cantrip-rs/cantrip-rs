use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::target_creature_gains_indestructible,
            "When this artifact enters, target creature gains indestructible until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{2}").and(SACRIFICE_THIS),
            |g, item| {
                effects::target_player_draws(g, item, 0, 1);
                Ok(())
            },
            "{2}, Sacrifice this artifact: Target player draws a card.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::MANHOLE_COVER
};
