use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Red creatures you control have first strike." (CR 604.1, 613.1f, 702.7): the color word is read through the source's text
/// (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::colored_creatures_you_control::<{ Color::Red as u8 }>,
        statics::have_first_strike,
        "Red creatures you control have first strike.",
    )],
    ..oracle::BLOODMARK_MENTOR
};
