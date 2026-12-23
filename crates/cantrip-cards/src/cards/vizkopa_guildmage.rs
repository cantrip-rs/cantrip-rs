use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you gain life this turn, each opponent loses that much life." (CR 603.7, 603.7b): the delayed triggered ability is
/// created as the ability resolves, lasts this turn, and triggers on each life gain by its controller, carrying the amount
/// gained as `data[0]` (CR 119.3).
fn each_opponent_loses_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, item.data[0] as i32);
    Ok(())
}

/// "{1}{W}{B}: Whenever you gain life this turn, each opponent loses that much life." (CR 603.7, 603.7a): the ability
/// creates the delayed triggered ability that the card's `delayed` list describes.
fn whenever_you_gain_life_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{W}{B}"), effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>, "{1}{W}{B}: Target creature gains lifelink until end of turn.")
            .targets(&[targets::CREATURE]),
        ability(
            cost("{1}{W}{B}"),
            whenever_you_gain_life_this_turn,
            "{1}{W}{B}: Whenever you gain life this turn, each opponent loses that much life.",
        ),
    ],
    delayed: &[triggered(
        triggers::YOU_GAIN_LIFE,
        each_opponent_loses_that_much,
        "Whenever you gain life this turn, each opponent loses that much life.",
    )],
    ..oracle::VIZKOPA_GUILDMAGE
};
