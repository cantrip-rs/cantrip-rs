use cantrip_api::*;
use cantrip_mechanics::{myriad, tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        myriad::TRIGGER,
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER,
            tokens::create_a_treasure,
            "Whenever this creature deals combat damage to a player, create a Treasure token.",
        ),
    ],
    delayed: &[myriad::EXILE],
    ..oracle::GOLDLUST_TRIAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
