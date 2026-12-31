use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes the target of a spell or ability, mill three cards." (CR 603.2, 701.17a) and "{2}{U}, {T}:
/// Prevent all combat damage that would be dealt to and dealt by target creature you control this turn." (CR 615.1): the
/// prevention listed first below, about the targeted creature.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY,
            effects::you_mill::<3>,
            "Whenever this creature becomes the target of a spell or ability, mill three cards.",
        ),
        ability(
            cost("{2}{U}").and(TAP),
            prevention::all_combat_damage_dealt_by_target_this_turn,
            "{2}{U}, {T}: Prevent all combat damage that would be dealt to and dealt by target creature you control this turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_TO_AND_BY.text("Prevent all combat damage that would be dealt to and dealt by target creature you control this turn.")],
    ..oracle::CEPHALID_ILLUSIONIST
};
