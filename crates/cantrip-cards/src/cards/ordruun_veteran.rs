use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature and at least two other creatures attack, this creature gains double strike until end of turn." (CR 508.1, 702.4b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::DoubleStrike),
        "Whenever this creature and at least two other creatures attack, this creature gains double strike until end of turn.",
    )],
    ..oracle::ORDRUUN_VETERAN
};
