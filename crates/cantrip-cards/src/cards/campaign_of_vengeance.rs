use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_ATTACKS,
        effects::defending_player_of_attacker_loses_1_you_gain_1,
        "Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life.",
    )],
    ..oracle::CAMPAIGN_OF_VENGEANCE
};
