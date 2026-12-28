use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_counting_attackers),
            effects::target_player_mills_that_many,
            "Whenever you attack with one or more creatures, target player mills that many cards.",
        )
        .targets(&[targets::PLAYER]),
        ability(cost("{2}{U}"), effects::put_this_into_library_below::<1>, "{2}{U}: Put this card from your graveyard into your library second from the top.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::SCREAMING_SWARM
};
