use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::lands;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_oracle as oracle;

/// "Whenever a Vampire you control attacks, each opponent loses 1 life and you gain 1 life" (CR 508.1m, 603.2, 119.3): each
/// attacking Vampire of its controller's, Sanctum Seeker included, triggers once; "Vampire" is read through the words of its
/// text (CR 612).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Vampire) }>),
        effects::each_opponent_loses_1_life_you_gain_1,
        "Whenever a Vampire you control attacks, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::SANCTUM_SEEKER
};
