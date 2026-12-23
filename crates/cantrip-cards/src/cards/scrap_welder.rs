use cantrip_api::*;
use cantrip_mechanics::{haste_until_end_of_turn, mana_value_x, targets::{self, filters}};
use cantrip_oracle as oracle;

/// "Target artifact card with mana value less than X from your graveyard" (CR 107.3a, 202.3, 115.1): X is the mana value of the
/// artifact sacrificed, announced first (CR 601.2b) and then read by the target chosen after it (`targets_after_x`, CR 601.2c).
/// The sacrificed artifact is paid for only after the target is chosen (CR 601.2h), so it is not in the graveyard then, and
/// mana value X is not less than X anyway. Before X is announced, any artifact card in the graveyard is allowed, since some X
/// would allow it.
fn artifact_card_in_your_graveyard_with_mana_value_less_than_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Artifact])
        && matches!(t, Target::Object(id) if q.announced_x().is_none_or(|x| q.mana_value(id) < x))
}

/// "Return target artifact card ... to the battlefield. It gains haste until end of turn." The card returns under the
/// controller of the ability, and the haste is from the ability's source (CR 611.2a); nothing if it is no longer a legal
/// target as the ability resolves (CR 608.2b).
fn return_target_artifact_card_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    haste_until_end_of_turn(g, item.object, returned);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(measured(&mana_value_x::SACRIFICE, filters::artifact)),
        return_target_artifact_card_with_haste,
        "{T}, Sacrifice an artifact with mana value X: Return target artifact card with mana value less than X from your graveyard to the battlefield. It gains haste until end of turn.",
    )
    .targets(&[target(artifact_card_in_your_graveyard_with_mana_value_less_than_x)])
    .targets_after_x()],
    ..oracle::SCRAP_WELDER
};
