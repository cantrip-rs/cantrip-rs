use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This spell can't be countered" (CR 101.2, 701.6a) and flying (CR 702.9) are core keywords from the content file.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_A_CARD,
            effects::damage_first_target::<1>,
            "Whenever you draw a card, Niv-Mizzet deals 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
        triggered(
            triggers::INSTANT_OR_SORCERY_SPELL_A_PLAYER_CASTS,
            |g, item| effects::draw(g, item, 1),
            "Whenever a player casts an instant or sorcery spell, you draw a card.",
        ),
    ],
    ..oracle::NIV_MIZZET_PARUN
};
