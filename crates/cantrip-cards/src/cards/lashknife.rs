use cantrip_api::*;
use cantrip_mechanics::{attach, lands, statics, targets};
use cantrip_oracle as oracle;

/// "If you control a Plains, you may tap an untapped creature you control rather than pay this spell's mana cost." (CR 118.9):
/// a permanent with the Plains land type. "Enchant creature" (CR 702.5a). "Enchanted creature has first strike." (CR 613.1f)
pub static CARD: CardDef = CardDef {
    ways: &[way(cantrip_mechanics::TAP_AN_UNTAPPED_CREATURE, ZoneKind::Hand, "Tap an untapped creature you control")
        .condition(statics::you_control_a::<{ lands::sub(Subtype::Plains) }>)],
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_first_strike, "Enchanted creature has first strike.")],
    enchant: Some(targets::CREATURE),
    ..oracle::LASHKNIFE
};
