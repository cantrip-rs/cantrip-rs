use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{EACH_OPPONENTS_UPKEEP, THIS_ENTERS}, you_have_delirium};
use cantrip_oracle as oracle;

/// "... this creature deals 1 damage to that player." The player is the upkeep's subject.
fn one_damage_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.damage_together(&[(item.object, Target::Player(player), 1)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::damage_each_opponent_n::<1>, "When this creature enters, it deals 1 damage to each opponent."),
        triggered(
            EACH_OPPONENTS_UPKEEP,
            one_damage_to_that_player,
            "Delirium \u{2014} At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, this creature deals 1 damage to that player.",
        )
        .condition(you_have_delirium),
    ],
    ..oracle::GIBBERING_FIEND
};
