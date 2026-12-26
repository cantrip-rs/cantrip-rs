use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT;
use cantrip_mechanics::{eternalize, that_player_discards_that_many};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            that_player_discards_that_many,
            "Whenever this creature deals combat damage to a player, that player discards that many cards.",
        )
        .damage_amount(),
        eternalize::ability(
            mana("{4}{B}{B}"),
            "Eternalize {4}{B}{B} ({4}{B}{B}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Wizard with no mana cost. Eternalize only as a sorcery.)",
        ),
    ],
    ..oracle::DREAMSTEALER
};
