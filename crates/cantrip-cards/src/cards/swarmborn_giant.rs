use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, statics, triggers};
use cantrip_oracle as oracle;

const MONSTROSITY: &str = "{4}{G}{G}: Monstrosity 2. (If this creature isn't monstrous, put two +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ARE_DEALT_COMBAT_DAMAGE,
            effects::sacrifice_self,
            "When you're dealt combat damage, sacrifice this creature.",
        ),
        ability(cost("{4}{G}{G}"), monstrosity::monstrosity_of_this::<2>, MONSTROSITY),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_monstrous,
        statics::have_reach,
        "As long as this creature is monstrous, it has reach.",
    )],
    ..oracle::SWARMBORN_GIANT
};
