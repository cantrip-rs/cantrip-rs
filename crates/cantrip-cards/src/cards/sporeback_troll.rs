use cantrip_api::*;
use cantrip_mechanics::{effects, graft::graft, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[
        graft("Graft 2 (This creature enters with two +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)"),
        ability(cost("{1}{G}"), regenerate::target_effect, "{1}{G}: Regenerate target creature with a +1/+1 counter on it.")
            .targets(&[targets::CREATURE_WITH_A_PLUS_ONE_COUNTER]),
    ],
    ..oracle::SPOREBACK_TROLL
};
