use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this land enters untapped, create a Food token." (CR 603.2, 111.10b): a Food only when the land is not entered tapped,
/// so the trigger is `triggers::THIS_ENTERS_UNTAPPED`.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS_UNTAPPED, tokens::create_a_food_token, "When this land enters untapped, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")")],
    enters: Some(lands::enters_tapped_unless_you_control_three_or_more_other::<{ lands::sub(Subtype::Forest) }>),
    ..oracle::GINGERBREAD_CABIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
