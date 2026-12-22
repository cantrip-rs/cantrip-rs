use cantrip_api::*;
use cantrip_mechanics::{effects, emerge, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{6}{B}"), targets::filters::creature, "Emerge {6}{B}")],
    abilities: &[triggered(CAST_THIS_SPELL, |g, item| effects::target_player_loses_life_you_gain_life(g, item, 3), "When you cast this spell, target opponent loses 3 life and you gain 3 life.").targets(&[targets::OPPONENT])],
    ..oracle::ABUNDANT_MAW
};
