use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Whenever this enchantment or another enchantment you control enters, you may put a +1/+1 counter on target creature."
    // (CR 603.2, 603.6a, 700.7): one trigger for this enchantment entering and one for each other enchantment you control entering.
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::may_put_a_plus_one_counter_on_target,
        "Whenever this enchantment or another enchantment you control enters, you may put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::OATH_OF_THE_ANCIENT_WOOD
};
