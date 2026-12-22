use cantrip_api::*;
use cantrip_mechanics::{commander, effects, library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Mill three cards, then you may put an artifact or land card from among the milled cards into your hand" (CR 701.17, 608.2c).
fn mill_three_then_may_take_an_artifact_or_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wanted = |c: &Chars| c.is(CardType::Artifact) || c.is(CardType::Land);
    library::mill_then_may_take_into_hand(g, item.controller, item.object, 3, "artifact or land card", wanted)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            mill_three_then_may_take_an_artifact_or_land,
            "When T'Chaka enters, mill three cards, then you may put an artifact or land card from among the milled cards into your hand.",
        ),
        ability(
            cost("{3}").and(EXILE_THIS),
            effects::become_monarch,
            "{3}, Exile this card from your graveyard: You become the monarch. Activate only if you control your commander.",
        )
        .from(ZoneKind::Graveyard)
        .condition(commander::you_control_your_commander),
    ],
    ..oracle::TCHAKA_VENERABLE_KING
};
