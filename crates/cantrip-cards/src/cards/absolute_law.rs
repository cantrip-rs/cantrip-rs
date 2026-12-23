use cantrip_api::*;
use cantrip_mechanics::{protection, statics};
use cantrip_oracle as oracle;

/// "All creatures have protection from red" (CR 702.16a, layer 6): every creature, whoever controls it, gains protection from
/// red. The colour is a word of this card's own text (CR 612.2), read by `protection::from_color`.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures,
        protection::from_color::<{ Color::Red as u8 }>,
        "All creatures have protection from red.",
    )],
    ..oracle::ABSOLUTE_LAW
};
