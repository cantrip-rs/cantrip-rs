use cantrip_api::*;
use cantrip_mechanics::rampage;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Haste",
    ],
    abilities: &[
        rampage::trigger::<1>("Rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each creature blocking it beyond the first.)"),
    ],
    ..oracle::BALDUVIAN_WAR_MAKERS
};
