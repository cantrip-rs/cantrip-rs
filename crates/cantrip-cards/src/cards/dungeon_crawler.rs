use cantrip_api::*;
use cantrip_mechanics::mana::enters_tapped;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

pub static EXTRA: &[&CardDef] = &[&UNDERCITY];

pub static CARD: CardDef = CardDef {
    // "This creature enters tapped." (CR 614.1d)
    enters: Some(enters_tapped),
    abilities: &[
        // "Whenever you complete a dungeon, you may return this card from your graveyard to your hand." (CR 309.7, 113.6k)
        triggered(
            triggers::YOU_COMPLETE_A_DUNGEON,
            effects::may_return_this_card_to_hand,
            "Whenever you complete a dungeon, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::DUNGEON_CRAWLER
};
