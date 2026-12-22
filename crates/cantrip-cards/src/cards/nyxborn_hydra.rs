use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, effects, statics};
use cantrip_oracle as oracle;

/// Bestow {X}{G}{G} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 for each +1/+1 counter on this Aura (CR 613.4c,
/// 122.1) and has reach and trample (CR 702.17, 702.19, 613.1f). The permanent enters with X +1/+1 counters on it (CR 614.1c,
/// 122.1), as a creature or as a bestowed Aura; the static counts the counters on the Aura itself, the source of the static.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::NYXBORN_HYDRA);

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    statics: &[
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            statics::plus_one_for_each_plus_one_counter_on_this,
            "Enchanted creature gets +1/+1 for each +1/+1 counter on this Aura.",
        ),
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::have_reach_and_trample,
            "Enchanted creature has reach and trample.",
        ),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{X}{G}{G}"),
    ..oracle::NYXBORN_HYDRA
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
