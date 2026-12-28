use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| tokens::investigate(g, item.controller), "When this enchantment enters, investigate."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
            effects::target_player_mills::<3>,
            "Whenever you sacrifice a Clue, target player mills three cards.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::FLEETING_MEMORIES
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
