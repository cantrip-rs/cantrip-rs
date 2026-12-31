use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{chosen_to_sacrifice, effects, players};
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new("SacrificeNontokenCreatureOrLoseLife", "sacrifice a nontoken creature instead of losing 4 life?", "Otherwise you lose 4 life", "Sacrifice a nontoken creature", "Lose 4 life");

/// "At the beginning of your end step, each player loses 4 life unless they sacrifice a nontoken creature of their choice." Every
/// player, the controller included, in turn order from the active player (CR 101.4), either sacrifices a nontoken creature they
/// control or loses 4 life; a player with no such creature, or who declines, loses the life. Then all of it happens together
/// (`Game::together`, CR 608.2d). Tomb of Annihilation's Sandfall Cell is the same shape with a different permanent filter.
fn each_player_loses_4_unless_sacrifices_nontoken_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &everyone, |g, player| {
        let creatures: Vec<ObjectId> = g
            .permanents_of(player)
            .into_iter()
            .filter(|&id| g.chars(id).is(CardType::Creature) && !g.state().obj(id).token && g.can_sacrifice(player, id))
            .collect();
        if creatures.is_empty() || !effects::ask_may(g, player, item.object, Purpose::Ask(&SACRIFICE))? {
            chosen.push(Together::Life { player, amount: -4 });
        } else {
            chosen.extend(chosen_to_sacrifice(g, player, item.object, 1, creatures)?.into_iter().map(|permanent| Together::Sacrifice { player, permanent }));
        }
        Ok(())
    })?;
    g.together(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        each_player_loses_4_unless_sacrifices_nontoken_creature,
        "At the beginning of your end step, each player loses 4 life unless they sacrifice a nontoken creature of their choice.",
    )],
    ..oracle::BELLOWING_MAULER
};
