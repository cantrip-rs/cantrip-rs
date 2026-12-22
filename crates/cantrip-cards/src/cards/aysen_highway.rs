use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{creatures_of_color, have_landwalk};
use cantrip_oracle as oracle;

/// "White creatures", whoever controls them, have plainswalk (CR 702.14a), given in layer 6 (CR 613.1f). Both "white" and "plains"
/// are words of its text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        creatures_of_color::<{ Color::White as u8 }>,
        have_landwalk::<{ lands::sub(Subtype::Plains) }>,
        "White creatures have plainswalk. (They can't be blocked as long as defending player controls a Plains.)",
    )],
    ..oracle::AYSEN_HIGHWAY
};
