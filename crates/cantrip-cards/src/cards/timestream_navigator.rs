use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_the_citys_blessing};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ascend: true,
    abilities: &[ability(
        cost("{2}{U}{U}, {T}").and(put_self_into_library(LibraryPlace::Bottom)),
        effects::take_an_extra_turn,
        "{2}{U}{U}, {T}, Put this creature on the bottom of its owner's library: Take an extra turn after this one. Activate only if you have the city's blessing.",
    )
    .condition(you_have_the_citys_blessing)],
    ..oracle::TIMESTREAM_NAVIGATOR
};
