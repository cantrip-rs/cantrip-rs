use cantrip_api::*;
use cantrip_mechanics::{effects, graft::graft, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<6>),
    abilities: &[
        graft("Graft 6 (This creature enters with six +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)"),
        ability(cost("{G}"), effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>, "{G}: Target creature with a +1/+1 counter on it gains trample until end of turn.")
            .targets(&[targets::CREATURE_WITH_A_PLUS_ONE_COUNTER]),
    ],
    ..oracle::CYTOSPAWN_SHAMBLER
};
