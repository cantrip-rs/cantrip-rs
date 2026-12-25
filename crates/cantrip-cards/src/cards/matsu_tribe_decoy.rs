use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G}"), effects::target_creature_blocks_this_creature_this_turn_if_able, "{2}{G}: Target creature blocks this creature this turn if able.")
            .targets(&[targets::CREATURE]),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
            effects::tap_that_creature_and_it_doesnt_untap,
            "Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.",
        ),
    ],
    ..oracle::MATSU_TRIBE_DECOY
};
