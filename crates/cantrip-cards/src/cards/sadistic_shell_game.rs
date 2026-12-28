use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select};
use cantrip_oracle as oracle;

/// "Starting with the next opponent in turn order, each player chooses a creature you don't control. Destroy the chosen
/// creatures." (CR 101.4, 608.2d, 701.8a): the caster chooses last, "you" is always the caster, and each choice is told to the
/// players choosing after (the ruling). A creature may be chosen by several players. Nothing is asked with no creature to
/// choose. All that were chosen are destroyed at once.
fn shell_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let order: Vec<PlayerId> = g.state().turn_order_from(you).filter(|&p| p != you).chain([you]).collect();
    let candidates: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.controller(id) != you).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &order, |g, who| {
        let rule = select::cards(select::exactly(1)).called("creature");
        for id in choose::select(g, who, item.object, Purpose::Destroy, candidates.clone(), rule)? {
            if !chosen.contains(&id) {
                chosen.push(id);
            }
        }
        Ok(())
    })?;
    g.destroy_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], shell_game), ..oracle::SADISTIC_SHELL_GAME };
