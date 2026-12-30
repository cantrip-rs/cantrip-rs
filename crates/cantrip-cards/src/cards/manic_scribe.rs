use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{EACH_OPPONENTS_UPKEEP, THIS_ENTERS}, you_have_delirium};
use cantrip_oracle as oracle;

/// "At the beginning of each opponent's upkeep, ... that player mills three cards." The player is the upkeep's subject.
fn that_player_mills_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.mill(player, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::each_opponent_mills::<3>, "When this creature enters, each opponent mills three cards."),
        triggered(
            EACH_OPPONENTS_UPKEEP,
            that_player_mills_three,
            "Delirium \u{2014} At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, that player mills three cards.",
        )
        .condition(you_have_delirium),
    ],
    ..oracle::MANIC_SCRIBE
};
