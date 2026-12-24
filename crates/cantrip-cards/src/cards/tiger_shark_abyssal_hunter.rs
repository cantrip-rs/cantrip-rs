use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            effects::this_connives,
            "Whenever Tiger Shark enters or attacks, he connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)",
        ),
        ability(
            cost("{4}{U/B}"),
            effects::this_cant_be_blocked_this_turn,
            "{4}{U/B}: Tiger Shark can't be blocked this turn.",
        ),
    ],
    ..oracle::TIGER_SHARK_ABYSSAL_HUNTER
};
