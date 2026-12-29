use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Exile all creatures. Each player creates a 0/0 green and blue Fractal creature token and puts a number of +1/+1 counters on it equal
/// to the total power of creatures they controlled that were exiled this way" (CR 608.2h, 111.1, 122.1): each creature's controller and
/// power are those it had as it left the battlefield. A total below zero puts no counter (CR 107.1b). All the tokens are made
/// together, then each player puts theirs.
fn exile_all_then_a_fractal_each(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(g);
    let powers: Vec<(PlayerId, i32)> = creatures.iter().map(|&id| (g.controller(id), g.chars(id).power.unwrap_or(0))).collect();
    g.exile_all(&creatures);
    g.end_sentence();
    let made = tokens::each_player_creates(g, &tokens::FRACTAL, 1)?;
    let puts: Vec<(PlayerId, ObjectId, CounterKind, i32)> = made
        .iter()
        .map(|&token| {
            let player = g.controller(token);
            let total: i32 = powers.iter().filter(|&&(whose, _)| whose == player).map(|&(_, power)| power).sum();
            (player, token, CounterKind::PlusOne, total.max(0))
        })
        .collect();
    g.add_counters_together_by(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exile_all_then_a_fractal_each), ..oracle::OVERSIMPLIFY };

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
