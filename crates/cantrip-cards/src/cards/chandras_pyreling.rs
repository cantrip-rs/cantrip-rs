use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::source_you_control_deals_noncombat_damage_to_an_opponent),
        |g, item| effects::this_gets_and_gains(g, item, 1, 0, Keyword::DoubleStrike),
        "Whenever a source you control deals noncombat damage to an opponent, this creature gets +1/+0 and gains double strike until end of turn.",
    )],
    ..oracle::CHANDRAS_PYRELING
};
