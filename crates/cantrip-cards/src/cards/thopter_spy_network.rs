use cantrip_api::*;
use cantrip_mechanics::triggers::{self, artifact_creature_you_control_deals_combat_damage_to_player};
use cantrip_mechanics::{artifacts_you_control, effects, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            tokens::create_a_thopter,
            "At the beginning of your upkeep, if you control an artifact, create a 1/1 colorless Thopter artifact creature token with flying.",
        )
        .condition(|q, asker| artifacts_you_control(q, asker.controller) >= 1),
        triggered(
            when_asked(EventMask::DAMAGE, artifact_creature_you_control_deals_combat_damage_to_player),
            |g, item| effects::draw(g, item, 1),
            "Whenever one or more artifact creatures you control deal combat damage to a player, draw a card.",
        )
        .sums_per_subject(),
    ],
    ..oracle::THOPTER_SPY_NETWORK
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
