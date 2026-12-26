use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{0}"), effects::this_gets_three_and_you_skip_your_next_turn, "{0}: This creature gets +3/+3 until end of turn. You skip your next turn. Activate only once each turn.")
        .once_each_turn()],
    ..oracle::CHRONATOG
};
