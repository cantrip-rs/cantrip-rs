use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, if you control another Human, draw a card." (CR 603.4): an intervening "if", asked as the creature
/// enters and again as the ability resolves. Another Human the controller controls counts; this creature does not count itself.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::draw_a_card,
        "When this creature enters, if you control another Human, draw a card.",
    )
    .condition(statics::you_control_another::<{ lands::sub(Subtype::Human) }>)],
    ..oracle::RESISTANCE_SQUAD
};
