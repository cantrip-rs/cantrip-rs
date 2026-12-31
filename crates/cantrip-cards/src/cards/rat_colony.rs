use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "This creature gets +1/+0 for each other Rat you control." "A deck can have any number of cards named Rat Colony" is a
/// deck-construction rule (CR 100.2a), not an ability: it is in no game and the deck checker reads it from the text.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_per_other_subtype_you_control::<{ lands::sub(Subtype::Rat) }, 1, 0>,
        "This creature gets +1/+0 for each other Rat you control.",
    )],
    ..oracle::RAT_COLONY
};
