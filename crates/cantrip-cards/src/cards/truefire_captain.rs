use cantrip_api::*;
use cantrip_mechanics::{effects, mentor, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        triggered(
            triggers::THIS_DEALT_DAMAGE,
            effects::this_deals_that_much_damage_to_target,
            "Whenever this creature is dealt damage, it deals that much damage to target player.",
        )
        .targets(&[targets::PLAYER])
        .damage_amount(),
    ],
    ..oracle::TRUEFIRE_CAPTAIN
};
