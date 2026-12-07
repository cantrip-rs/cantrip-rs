use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ARTIFACT_SPELL_YOU_CAST,
            tokens::create_a_thopter,
            "Whenever you cast an artifact spell, create a 1/1 colorless Thopter artifact creature token with flying.",
        ),
        ability(
            cost("{1}{U}").and(sacrifice(2, targets::filters::artifact)),
            |g, item| effects::draw(g, item, 1),
            "{1}{U}, Sacrifice two artifacts: Draw a card.",
        ),
    ],
    ..oracle::SAI_MASTER_THOPTERIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
