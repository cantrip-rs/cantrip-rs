use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

fn has_first_strike(q: &dyn Query, asker: &Asker) -> bool {
    q.chars(asker.source).keywords.has(Keyword::FirstStrike)
}

fn lacks_first_strike(q: &dyn Query, asker: &Asker) -> bool {
    !has_first_strike(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::counters_on_self::<{ CounterKind::FirstStrike as usize }, 1>,
            "Whenever this creature attacks, if it doesn't have first strike, put a first strike counter on it.",
        )
        .condition(lacks_first_strike),
        triggered(
            triggers::THIS_ATTACKS,
            |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::DoubleStrike),
            "Whenever this creature attacks, if it has first strike, it gains double strike until end of turn.",
        )
        .condition(has_first_strike),
    ],
    ..oracle::MOMENTUM_RUMBLER
};
