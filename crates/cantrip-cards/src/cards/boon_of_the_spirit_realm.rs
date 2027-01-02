use cantrip_api::*;
use cantrip_mechanics::{effects, statics::{plus_pt_per_counter_on_this, your_creatures}, triggers::ENCHANTMENT_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ENCHANTMENT_YOU_CONTROL_ENTERS,
        effects::counters_on_self::<{ CounterKind::Blessing as usize }, 1>,
        "Constellation \u{2014} Whenever this enchantment or another enchantment you control enters, put a blessing counter on this enchantment.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures,
        plus_pt_per_counter_on_this::<{ CounterKind::Blessing as usize }, 1, 1>,
        "Creatures you control get +1/+1 for each blessing counter on this enchantment.",
    )],
    ..oracle::BOON_OF_THE_SPIRIT_REALM
};
