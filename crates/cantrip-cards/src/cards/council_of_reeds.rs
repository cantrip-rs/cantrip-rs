use cantrip_api::*;
use cantrip_mechanics::{copy, history, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    legend_rule_exempt: &[statics::creature_you_control],
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        |g, item| copy::create_token_copy_of_it(g, item, |_, values| values),
        "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a token that's a copy of Council of Reeds.",
    )
    .condition(history::you_cast_a_noncreature_spell_this_turn)],
    ..oracle::COUNCIL_OF_REEDS
};
