use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to target creature with flying.")
            .targets(&[targets::CREATURE_WITH_FLYING]),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_a_creature),
            effects::tap_that_creature_and_it_doesnt_untap,
            "Whenever this creature deals damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.",
        ),
    ],
    ..oracle::MATSU_TRIBE_SNIPER
};
