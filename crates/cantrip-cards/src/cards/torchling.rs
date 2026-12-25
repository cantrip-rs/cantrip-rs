use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target spell that targets only this creature" (CR 115.1): a spell whose every target is this creature, counted once or several
/// times over; a spell with any other target does not qualify.
fn spell_that_targets_only_this_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(spell) = t else { return false };
    targets::spell_targeting_only_one_object(q, spell).is_some_and(|(_, object)| object == asker.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}"), effects::untap_self, "{R}: Untap this creature."),
        ability(cost("{R}"), effects::target_creature_blocks_this_creature_this_turn_if_able, "{R}: Target creature blocks this creature this turn if able.")
            .targets(&[targets::CREATURE]),
        ability(cost("{R}"), effects::change_first_target, "{R}: Change the target of target spell that targets only this creature.")
            .targets(&[target(spell_that_targets_only_this_creature)]),
        ability(cost("{1}"), effects::this_gets::<1, -1>, "{1}: This creature gets +1/-1 until end of turn."),
        ability(cost("{1}"), effects::this_gets::<-1, 1>, "{1}: This creature gets -1/+1 until end of turn."),
    ],
    ..oracle::TORCHLING
};
