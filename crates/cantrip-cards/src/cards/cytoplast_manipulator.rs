use cantrip_api::*;
use cantrip_mechanics::{effects, graft::graft, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[
        graft("Graft 2 (This creature enters with two +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)"),
        ability(cost("{U}, {T}"), effects::gain_control_of_target_while_source_on_battlefield, "{U}, {T}: Gain control of target creature with a +1/+1 counter on it for as long as this creature remains on the battlefield.")
            .targets(&[targets::CREATURE_WITH_A_PLUS_ONE_COUNTER]),
    ],
    ..oracle::CYTOPLAST_MANIPULATOR
};
