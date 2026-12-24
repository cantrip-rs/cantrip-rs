use cantrip_api::*;
use cantrip_mechanics::{targets, targets::filters};
use cantrip_oracle as oracle;

/// Which part of the second ability's cost exiles the card: {T} is part 0, the sacrifice part 1, the exile part 2.
const EXILED: CostPart = CostPart(2);

/// "Sacrifice two artifact tokens": an artifact token its controller controls (CR 111.1, 701.21a).
fn artifact_token_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    targets::token_you_control(q, asker, id) && q.chars(id).is(CardType::Artifact)
}

/// "{2}, {T}: Create a token that's a copy of up to one target artifact token you control. Mill two cards." (CR 707.2, 111.1,
/// 701.17a): nothing is copied if no target was chosen or it is no longer legal (CR 608.2b), but the two cards are always milled.
fn copy_up_to_one_artifact_token_and_mill_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(token) = targets::object(g, item, 0) {
        g.create_token_copies(token, item.controller, 1)?;
    }
    g.mill_together(&[(item.controller, 2)]);
    Ok(())
}

/// "Create a token that's a copy of the exiled card, except it's an artifact in addition to its other types." (CR 707.2, 111.1,
/// 607.2a): the card exiled to pay the cost, as it is in exile, or last was there if it has left (CR
/// 400.7, 608.2h): its copiable values with the artifact type added.
fn copy_the_card_exiled_as_cost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.history().ability_cost_objects(item.serial, EXILED).find_map(|card| g.obj(card).became);
    let Some(card) = exiled else { return Ok(()) };
    g.create_token_copies_of(g.copiable_values(card).with_type(CardType::Artifact), item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}").and(TAP), copy_up_to_one_artifact_token_and_mill_two, "{2}, {T}: Create a token that's a copy of up to one target artifact token you control. Mill two cards.")
            .targets(&[targets::ARTIFACT_TOKEN_YOU_CONTROL.between(0, 1)]),
        ability(
            cost("{1}{W}{U}{B}").and(TAP).and(sacrifice(2, artifact_token_you_control)).and(exile_from_graveyard_of(1, filters::artifact_or_creature)),
            copy_the_card_exiled_as_cost,
            "{1}{W}{U}{B}, {T}, Sacrifice two artifact tokens, Exile an artifact or creature card from your graveyard: Create a token that's a copy of the exiled card, except it's an artifact in addition to its other types. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::TAWNOS_SOLEMN_SURVIVOR
};
