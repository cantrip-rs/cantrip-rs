use cantrip_api::*;
use cantrip_mechanics::{class, cost_reduction, effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. For as long as it remains exiled, it has 'You may cast this card from exile as long as
/// you've cast another spell this turn'" (CR 601.3, 611.2a): the permission is the card's own, so it outlasts this Class. It is
/// to cast, so a land stays exiled.
fn exile_the_top_card_castable_after_another_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    library::exile_top_may_play(g, you, 1, you, PlayGrant { when: Some(PlayCondition::CastASpellThisTurn), ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        class::level_two("{W}{U}", "{W}{U}: Level 2"),
        triggered(
            class::BECOMES_LEVEL_TWO,
            effects::return_first_target_to_hand,
            "When this Class becomes level 2, return up to one target nonland permanent to its owner's hand.",
        )
        .targets(&[targets::NONLAND_PERMANENT.between(0, 1)]),
        class::level_three("{1}{W}{U}", "{1}{W}{U}: Level 3"),
        triggered(
            triggers::YOUR_UPKEEP,
            exile_the_top_card_castable_after_another_spell,
            "At the beginning of your upkeep, exile the top card of your library. For as long as it remains exiled, it has \"You may cast this card from exile as long as you've cast another spell this turn.\"",
        )
        .only_if(class::level_at_least::<3>),
    ],
    cost_changes: &[cost_reduction::second_spell_you_cast_each_turn_costs_less::<1>],
    ..oracle::MONK_CLASS
};
