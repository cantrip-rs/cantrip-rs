use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        effects::this_gains_first_strike,
        "Landfall \u{2014} Whenever a land you control enters, this creature gains first strike until end of turn.",
    )],
    ..oracle::BELLIGERENT_WHIPTAIL
};
