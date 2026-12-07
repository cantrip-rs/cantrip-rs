use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "If you cast it" (CR 603.4) is asked as it triggers and again as it resolves, so an opponent's copy of the trigger
        // (Return the Favor) - controlled by a player who did not cast Zacama - untaps nothing.
        triggered(triggers::THIS_ENTERS, effects::untap_all_lands_you_control, "When Zacama enters, if you cast it, untap all lands you control.")
            .condition(triggers::if_you_cast_it),
        ability(cost("{2}{R}"), effects::damage_first_target::<3>, "{2}{R}: Zacama deals 3 damage to target creature.").targets(&[targets::CREATURE]),
        ability(cost("{2}{G}"), effects::destroy_first_target, "{2}{G}: Destroy target artifact or enchantment.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
        ability(cost("{2}{W}"), |g, item| effects::gain_life(g, item, 3), "{2}{W}: You gain 3 life."),
    ],
    ..oracle::ZACAMA_PRIMAL_CALAMITY
};
