use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "If you control a Swamp, you may pay 2 life rather than pay this spell's mana cost." The condition is read as the spell is cast
/// (CR 118.9), through the spell's own words (statics::you_control_a). "Target creature gets +2/+0 until end of turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<2, 0>),
    ways: &[way(Cost::pay_life(2), ZoneKind::Hand, "Pay 2 life")
        .condition(statics::you_control_a::<{ lands::sub(Subtype::Swamp) }>)],
    ..oracle::ROUSE
};
