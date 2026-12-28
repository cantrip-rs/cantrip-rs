use cantrip_api::*;
use cantrip_mechanics::{offspring, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: Some(offspring::kicker(mana("{1}"))),
    abilities: &[
        offspring::trigger("Offspring {1} (You may pay an additional {1} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)"),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            tokens::create_that_many_tapped_treasures,
            "Whenever this creature deals combat damage to a player, create that many tapped Treasure tokens.",
        ),
    ],
    ..oracle::PROSPEROUS_BANDIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
