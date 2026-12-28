use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, |g, item| tokens::investigate(g, item.controller), "At the beginning of your upkeep, investigate."),
        triggered(
            triggers::YOU_DRAW_YOUR_SECOND_CARD,
            effects::two_plus_one_counters_on_this,
            "Whenever you draw your second card each turn, put two +1/+1 counters on Morska.",
        ),
    ],
    // "You have no maximum hand size." (CR 402.2)
    play_rules: &[PlayRule::MaximumHandSize(None)],
    ..oracle::MORSKA_UNDERSEA_SLEUTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
