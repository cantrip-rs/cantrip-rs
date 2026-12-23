use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{1}{U}{R}: Draw a card, then discard a card" (CR 121.1, 701.9).
        ability(cost("{1}{U}{R}"), effects::draw_then_discard::<1, 1>, "{1}{U}{R}: Draw a card, then discard a card."),
        ability(cost("{2}{U}{R}"), copy::copy_target_spell, "{2}{U}{R}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.")
            .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL]),
    ],
    ..oracle::NIVIX_GUILDMAGE
};
