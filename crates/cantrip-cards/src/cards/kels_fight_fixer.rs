use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_SACRIFICE_A_CREATURE,
            |g, item| effects::may_pay_to_draw(g, item, cost("{U/B}")),
            "Whenever you sacrifice a creature, you may pay {U/B}. If you do, draw a card.",
        ),
        ability(
            cost("{1}").and(sacrifice(1, targets::filters::creature)),
            effects::this_gains_indestructible,
            "{1}, Sacrifice a creature: Kels gains indestructible until end of turn.",
        ),
    ],
    ..oracle::KELS_FIGHT_FIXER
};
