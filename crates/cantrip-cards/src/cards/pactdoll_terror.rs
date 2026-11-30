use cantrip_api::*;
use cantrip_mechanics::effects::each_opponent_loses_1_life_you_gain_1;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ARTIFACT }>),
        each_opponent_loses_1_life_you_gain_1,
        "Whenever this creature or another artifact you control enters, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::PACTDOLL_TERROR
};
