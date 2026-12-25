use cantrip_api::*;
use cantrip_mechanics::lands::BASIC_LAND_TYPES;
use cantrip_mechanics::{effects, targets, text_change};
use cantrip_oracle as oracle;

/// "Choose a land type and a basic land type. Each land of the first chosen type becomes the second chosen type until end of
/// turn." (CR 205.3i, 305.7, 611.2c): any land type first, then a basic one, as the spell resolves; every land that has the first type
/// then loses its land types and abilities for the second.
fn one_type_becomes_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let first = text_change::one_subtype(g, you, item.object, SubtypeSet::LAND_TYPES.iter().collect(), WordUse::FirstChosen)?;
    let second = text_change::one_subtype(g, you, item.object, BASIC_LAND_TYPES.to_vec(), WordUse::SecondChosen)?;
    g.end_sentence();
    let lands: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Land) && g.chars(id).has_subtype(first))
        .collect();
    instruction(g, |g| {
        for land in lands {
            g.add_effect(item.object, land, EffectKind::SetLandType(second), Duration::EndOfTurn);
        }
    });
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::target_player_mills::<4>, "Target player mills four cards.").targets(&[targets::PLAYER]),
    mode(
        one_type_becomes_another,
        "Choose a land type and a basic land type. Each land of the first chosen type becomes the second chosen type until end of turn.",
    ),
    mode(effects::target_creature_phases_out, "Target artifact phases out.").targets(&[targets::ARTIFACT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::VISION_CHARM };
