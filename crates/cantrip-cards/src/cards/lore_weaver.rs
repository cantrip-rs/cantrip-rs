use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Ley Weaver",
            "Partner with Ley Weaver (When this creature enters, target player may put Ley Weaver into their hand from their library, then shuffle.)"
        ),
        ability(cost("{5}{U}{U}"), effects::first_target_player_draws::<2>, "{5}{U}{U}: Target player draws two cards.").targets(&[targets::PLAYER]),
    ],
    ..oracle::LORE_WEAVER
};
