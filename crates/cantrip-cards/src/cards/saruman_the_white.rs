use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{flurry, tokens};
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        flurry::trigger("Whenever you cast your second spell each turn, amass Orcs 2.", amass_orcs::<2>),
    ],
    ..oracle::SARUMAN_THE_WHITE
};
