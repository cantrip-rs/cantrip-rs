use cantrip_api::*;
use cantrip_mechanics::{effects, fight, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Return target Human you control to its owner's hand. Kogla gains indestructible until end of turn." (CR 400.3, 702.12b,
/// 608.2b): an illegal target leaves the ability unresolved, so Kogla gains nothing.
fn return_human_then_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(human) = targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[human]);
    g.end_sentence();
    effects::this_gains_until_end_of_turn(g, item, Keyword::Indestructible)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, fight::this_fights_first_target, "When Kogla enters, it fights up to one target creature you don't control.")
            .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()]),
        triggered(triggers::THIS_ATTACKS, effects::destroy_first_target, "Whenever Kogla attacks, destroy target artifact or enchantment defending player controls.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_DEFENDING_PLAYER_CONTROLS]),
        ability(cost("{1}{G}"), return_human_then_indestructible, "{1}{G}: Return target Human you control to its owner's hand. Kogla gains indestructible until end of turn.")
            .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Human) }>)]),
    ],
    ..oracle::KOGLA_THE_TITAN_APE
};
