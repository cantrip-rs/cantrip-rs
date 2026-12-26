use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{R}")),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::discard_hand_then_draw(g, item, 2), "When this creature enters, if it was kicked, discard your hand, then draw two cards.")
        .condition(kicker::was_kicked)],
    ..oracle::BATTLEWING_MYSTIC
};
