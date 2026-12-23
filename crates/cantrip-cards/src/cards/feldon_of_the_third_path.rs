use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target creature card in your graveyard, except it's an artifact in addition to its other types.
/// It gains haste. Sacrifice it at the beginning of the next end step" (CR 707.2, 707.9b, 613.1f, 603.7): the token has the card's
/// copiable values plus the artifact type; haste is an effect on the token, not a copiable value. Nothing is made if the target is
/// no longer a legal target (CR 608.2b).
fn copy_creature_card_as_artifact_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(target).with_type(CardType::Artifact);
    copy::create_token_copy_with_haste_sacrificed_at_end_step(g, item, values, Duration::Indefinite, 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}").and(TAP),
        copy_creature_card_as_artifact_with_haste,
        "{2}{R}, {T}: Create a token that's a copy of target creature card in your graveyard, except it's an artifact in addition to its other types. It gains haste. Sacrifice it at the beginning of the next end step.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[copy::SACRIFICE_IT_AT_END_STEP],
    ..oracle::FELDON_OF_THE_THIRD_PATH
};
