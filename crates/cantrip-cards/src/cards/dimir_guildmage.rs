use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{U}"), |g, item| Ok(effects::target_player_draws(g, item, 0, 1)), "{3}{U}: Target player draws a card. Activate only as a sorcery.")
            .targets(&[targets::PLAYER])
            .sorcery_speed(),
        ability(cost("{3}{B}"), effects::target_player_discards::<1>, "{3}{B}: Target player discards a card. Activate only as a sorcery.")
            .targets(&[targets::PLAYER])
            .sorcery_speed(),
    ],
    ..oracle::DIMIR_GUILDMAGE
};
