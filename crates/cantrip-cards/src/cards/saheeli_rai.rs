use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{copy, delayed, effects, library, targets};
use cantrip_oracle as oracle;

/// "Scry 1. Saheeli Rai deals 1 damage to each opponent." (CR 701.22, 120.2): in that order.
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 1)?;
    effects::damage_each_opponent(g, item, 1);
    Ok(())
}

/// "Create a token that's a copy of target artifact or creature you control, except it's an artifact in addition to its other types.
/// That token gains haste. Exile it at the beginning of the next end step." (CR 707.2, 707.9b, 611.2a, 603.7c): the artifact type is
/// one of the token's copiable values, the haste is not; the delayed ability is about the token made here.
fn copy_as_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(original).with_type(CardType::Artifact);
    let made = copy::create_token_copy_with_haste(g, item, values, Duration::Indefinite)?;
    delayed::at_next_end_step_about(g, item, 0, &made);
    Ok(())
}

const THREE_ARTIFACTS: Selection = Selection::of(select::up_to(3), &[select::ARTIFACT, select::DIFFERENT_NAMES]).called("artifact");

/// "Search your library for up to three artifact cards with different names, put them onto the battlefield, then shuffle." (CR 701.23)
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, THREE_ARTIFACTS, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Scry 1. Saheeli Rai deals 1 damage to each opponent."),
        ability(
            loyalty(-2),
            copy_as_an_artifact,
            "\u{2212}2: Create a token that's a copy of target artifact or creature you control, except it's an artifact in addition to its other types. That token gains haste. Exile it at the beginning of the next end step.",
        )
        .targets(&[targets::ARTIFACT_OR_CREATURE_YOU_CONTROL]),
        ability(
            loyalty(-7),
            search,
            "\u{2212}7: Search your library for up to three artifact cards with different names, put them onto the battlefield, then shuffle.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::SAHEELI_RAI
};
