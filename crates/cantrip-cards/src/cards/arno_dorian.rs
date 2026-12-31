use cantrip_api::*;
use cantrip_mechanics::{disguise, lands, statics};
use cantrip_oracle as oracle;

/// Deathtouch is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    ways: &[disguise::way(Cost::mana(mana("{B}{R}")), "Disguise {B}{R}")],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Assassin) }>,
        statics::plus_pt::<2, 0>,
        "Other Assassins you control get +2/+0.",
    )],
    ..oracle::ARNO_DORIAN
};
