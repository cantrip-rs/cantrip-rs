use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, your_creature_tokens};
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Creature tokens you control have flying." A static ability (CR 604.1) that grants flying in layer 6 (CR 613.1f) to the
/// creature tokens its controller controls (CR 111.1, 702.9).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creature_tokens,
        have_flying,
        "Creature tokens you control have flying.",
    )],
    abilities: &[ability(
        cost("{2}{G}{U}, {T}").and(sacrifice(1, targets::token_you_control)),
        tokens::create_a_4_4_beast,
        "{2}{G}{U}, {T}, Sacrifice a token: Create a 4/4 green Beast creature token. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::COMBINE_CHRYSALIS
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_4_4];
