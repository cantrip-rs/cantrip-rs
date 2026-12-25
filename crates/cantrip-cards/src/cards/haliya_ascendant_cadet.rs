use cantrip_api::*;
use cantrip_mechanics::triggers::{creature_you_control_with_a_plus_one_counter_deals_combat_damage_to_player, THIS_ENTERS_OR_ATTACKS};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS_OR_ATTACKS,
            effects::plus_one_counter_on_target,
            "Whenever Haliya enters or attacks, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        // "One or more creatures ... deal combat damage to a player" (CR 603.2c): one trigger for each player the batch damaged,
        // however many of the creatures dealt it. The counter must be on the creature when the damage is dealt (the 2025-07-25 ruling).
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_with_a_plus_one_counter_deals_combat_damage_to_player),
            effects::draw_a_card,
            "Whenever one or more creatures you control with +1/+1 counters on them deal combat damage to a player, draw a card.",
        )
        .sums_per_subject(),
    ],
    ..oracle::HALIYA_ASCENDANT_CADET
};
