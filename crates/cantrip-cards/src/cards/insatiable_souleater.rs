use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G/P}"),
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Trample),
        "{G/P}: This creature gains trample until end of turn.",
    )],
    ..oracle::INSATIABLE_SOULEATER
};
