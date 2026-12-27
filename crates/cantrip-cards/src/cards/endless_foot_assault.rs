use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{1}{W}")),
    abilities: &[
        triggers::SQUAD,
        triggered(
            triggers::YOU_ATTACK,
            |g, item| tokens::one_attacking_token_for_each_opponent(g, item, &tokens::NINJA),
            "Whenever you attack, for each opponent, create a 1/1 black Ninja creature token that's tapped and attacking that player.",
        ),
    ],
    ..oracle::ENDLESS_FOOT_ASSAULT
};

pub static EXTRA: &[&CardDef] = &[&tokens::NINJA];
