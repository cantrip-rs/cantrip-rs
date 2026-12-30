use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, create a 1/1 green Saproling creature token." (CR 603.2, 111.1): the shared
/// `tokens::create_a_saproling` makes one token under the controller of the Sporemound as the trigger resolves; a land entering
/// under the opponent's control does not trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        tokens::create_a_saproling,
        "Landfall \u{2014} Whenever a land you control enters, create a 1/1 green Saproling creature token.",
    )],
    ..oracle::SPOREMOUND
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
