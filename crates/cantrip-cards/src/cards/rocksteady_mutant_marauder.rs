use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Bebop, Skull & Crossbones", "Partner with Bebop, Skull & Crossbones (When this creature enters, target player may put Bebop into their hand from their library, then shuffle.)"),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_you_control_enters::<{ CardType::Creature as u8 }>),
            effects::plus_one_counter_on_target,
            "Whenever another nontoken creature you control enters, put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::ROCKSTEADY_MUTANT_MARAUDER
};
