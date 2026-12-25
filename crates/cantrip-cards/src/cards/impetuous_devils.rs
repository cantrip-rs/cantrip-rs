use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // When this creature attacks, up to one target creature the defending player controls must block it this combat if able
        // (CR 508.1, 509.1b-c, 115.1); the target is optional, so no creature may be chosen.
        triggered(
            triggers::THIS_ATTACKS_SUBJECT,
            effects::target_creature_blocks_this_attacker_this_combat_if_able,
            "When this creature attacks, up to one target creature defending player controls blocks it this combat if able.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS.optional()]),
        // At each end step, the ability's controller sacrifices this creature (CR 603.2, 701.21a).
        triggered(
            triggers::EACH_END_STEP,
            effects::sacrifice_self,
            "At the beginning of the end step, sacrifice this creature.",
        ),
    ],
    ..oracle::IMPETUOUS_DEVILS
};
