use cantrip_api::*;
use cantrip_mechanics::{statics, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    untap_limits: &[UntapLimit { applies: statics::every_player_while_this_is_untapped, permanents: filters::land, amount: 1 }],
    ..oracle::WINTER_ORB
};
