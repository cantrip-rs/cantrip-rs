use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Rally — Whenever this creature or another Ally you control enters, each opponent loses 1 life and you gain 1 life." (CR 603.1,
/// 207.2c): the ability is the Ally ability of its creature type's rally; this creature entering triggers it too, and each Ally
/// that enters under the same control while this one is on the battlefield triggers it once more.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(
            EventMask::ZONE_CHANGE,
            triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>,
        ),
        effects::each_opponent_loses_1_life_you_gain_1,
        "Rally — Whenever this creature or another Ally you control enters, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::KALASTRIA_HEALER
};
