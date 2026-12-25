use cantrip_api::*;
use cantrip_mechanics::bolster;
use cantrip_mechanics::lands;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_oracle as oracle;

/// "Whenever a Dragon you control attacks, bolster 2" (CR 701.39a, 508.3a, 603.2): each attacking Dragon of its
/// controller's triggers once; "Dragon" is read through the words of its text (CR 612).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Dragon) }>),
        bolster::effect::<2>,
        "Whenever a Dragon you control attacks, bolster 2.",
    )],
    ..oracle::DROMOKA_THE_ETERNAL
};
