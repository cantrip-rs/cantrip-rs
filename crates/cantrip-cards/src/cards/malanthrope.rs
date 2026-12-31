use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Scavenge the Dead" is the ability's ability word (CR 207.2c); it has no rules meaning of its own.
    abilities: &[triggered(
        THIS_ENTERS,
        effects::exile_first_target_players_graveyard_then_grow_per_creature_card,
        "Scavenge the Dead — When this creature enters, exile target player's graveyard. Put a +1/+1 counter on this creature for each creature card exiled this way.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::MALANTHROPE
};
