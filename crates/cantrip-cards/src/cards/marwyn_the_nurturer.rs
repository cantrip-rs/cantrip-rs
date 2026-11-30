use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::{lands, mana, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Elf) }>),
            plus_one_counter_on_this,
            "Whenever another Elf you control enters, put a +1/+1 counter on Marwyn.",
        ),
        mana_ability(TAP, add_by(mana::add_green_equal_to_its_power), "{T}: Add an amount of {G} equal to Marwyn's power."),
    ],
    ..oracle::MARWYN_THE_NURTURER
};
