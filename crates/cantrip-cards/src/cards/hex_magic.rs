use cantrip_api::*;
use cantrip_mechanics::hand;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], hand::exile_your_hand_draw_that_many_and_may_play_the_exiled), ..oracle::HEX_MAGIC };
