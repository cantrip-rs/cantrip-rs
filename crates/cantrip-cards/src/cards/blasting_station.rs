use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(sacrifice(1, targets::filters::creature)), effects::damage_first_target::<1>, "{T}, Sacrifice a creature: Blasting Station deals 1 damage to any target.")
            .targets(&[targets::ANY]),
        triggered(triggers::CREATURE_ENTERS, effects::may_untap_self, "Whenever a creature enters, you may untap Blasting Station."),
    ],
    ..oracle::BLASTING_STATION
};
