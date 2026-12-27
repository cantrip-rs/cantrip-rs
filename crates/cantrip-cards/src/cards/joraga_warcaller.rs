use cantrip_api::*;
use cantrip_mechanics::{kicker, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{1}{G}")),
    enters: Some(kicker::enters_with_counters::<{ CounterKind::PlusOne as usize }>),
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>,
        statics::plus_pt_per_counter_on_this::<{ CounterKind::PlusOne as usize }, 1, 1>,
        "Other Elf creatures you control get +1/+1 for each +1/+1 counter on this creature.",
    )],
    ..oracle::JORAGA_WARCALLER
};
