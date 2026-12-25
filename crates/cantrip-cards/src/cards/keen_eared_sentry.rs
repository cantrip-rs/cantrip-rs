use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    player_keywords: &[statics::YOU_HAVE_HEXPROOF],
    cant_venture: &[statics::opponents_cant_venture_more_than_once_each_turn],
    ..oracle::KEEN_EARED_SENTRY
};
