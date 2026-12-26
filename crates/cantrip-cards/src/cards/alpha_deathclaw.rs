use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, targets, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "When this creature enters or becomes monstrous, destroy target permanent.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS_OR_BECOMES_MONSTROUS, effects::destroy_first_target, TEXT).targets(&[targets::PERMANENT]),
        ability(cost("{5}{B}{G}"), monstrosity::monstrosity_of_this::<4>, "{5}{B}{G}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and it becomes monstrous.)"),
    ],
    ..oracle::ALPHA_DEATHCLAW
};
