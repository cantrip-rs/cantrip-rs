use cantrip_api::*;
use cantrip_mechanics::{effects, graft::graft, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<3>),
    abilities: &[
        graft("Graft 3 (This creature enters with three +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)"),
        ability(cost("{1}"), effects::first_target_gains_flying, "{1}: Target creature with a +1/+1 counter on it gains flying until end of turn.")
            .targets(&[targets::CREATURE_WITH_A_PLUS_ONE_COUNTER]),
    ],
    ..oracle::HELIUM_SQUIRTER
};
