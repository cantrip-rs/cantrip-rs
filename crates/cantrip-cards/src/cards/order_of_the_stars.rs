use cantrip_api::*;
use cantrip_mechanics::{effects, protection};
use cantrip_oracle as oracle;

/// "As this creature enters, choose a color. This creature has protection from the chosen color." (CR 702.16a, 614.12)
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    statics: &[protection::from_chosen_color("This creature has protection from the chosen color.")],
    ..oracle::ORDER_OF_THE_STARS
};
