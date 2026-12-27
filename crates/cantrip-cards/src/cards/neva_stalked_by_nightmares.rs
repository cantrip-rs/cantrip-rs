use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return target creature or enchantment card from your graveyard to your hand.")
            .targets(&[targets::CREATURE_OR_ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::type_you_control_to_graveyard::<{ CardType::Enchantment as u8 }>),
            effects::plus_one_counter_on_this_and_scry::<1>,
            "Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1 counter on this creature, then scry 1.",
        ),
    ],
    ..oracle::NEVA_STALKED_BY_NIGHTMARES
};
