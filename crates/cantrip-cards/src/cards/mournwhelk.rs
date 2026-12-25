use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{3}{B}")), "Evoke {3}{B}")],
    abilities: &[
        evoke::sacrifice_trigger("When Mournwhelk enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, effects::target_player_discards::<2>, "When this creature enters, target player discards two cards.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::MOURNWHELK
};
