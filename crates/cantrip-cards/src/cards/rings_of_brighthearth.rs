use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ACTIVATE_A_NONMANA_ABILITY,
        |g, item| copy::may_pay_to_copy_the_activated_ability(g, item, cost("{2}")),
        "Whenever you activate an ability, if it isn't a mana ability, you may pay {2}. If you do, copy that ability. You may choose new targets for the copy.",
    )],
    ..oracle::RINGS_OF_BRIGHTHEARTH
};
