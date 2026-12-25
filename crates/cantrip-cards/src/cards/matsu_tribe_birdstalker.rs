use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
            effects::tap_that_creature_and_it_doesnt_untap,
            "Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.",
        ),
        ability(cost("{G}"), effects::this_gains_reach, "{G}: This creature gains reach until end of turn."),
    ],
    ..oracle::MATSU_TRIBE_BIRDSTALKER
};
