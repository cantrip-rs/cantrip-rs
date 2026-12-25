use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select};
use cantrip_oracle as oracle;

fn creatures_controlled_by(g: &dyn Game, player: PlayerId) -> Vec<ObjectId> {
    effects::creatures_on_the_battlefield(g).into_iter().filter(|&c| g.controller(c) == player).collect()
}

/// "Choose a creature you control, then each opponent chooses a creature they control with equal or lesser power. If you chose a
/// creature this way, exile each creature not chosen by any player this way." (CR 101.4, 608.2c): the choices are made as the
/// spell resolves and target nothing; the opponents choose in turn order, one with no such creature none. If the controller has
/// no creature to choose, nothing is exiled (the card's ruling).
fn exile_each_creature_no_player_chose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mine = creatures_controlled_by(g, you);
    let picked = choose::select(g, you, item.object, Purpose::Choose, mine, select::creature_permanents(select::exactly(1)))?;
    let Some(&first) = picked.first() else { return Ok(()) };
    let power = g.chars(first).power;
    let mut chosen: Vec<ObjectId> = vec![first];
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let in_turn: Vec<PlayerId> = g.state().apnap().filter(|p| opponents.contains(p)).collect();
    players::each_in_turn(g, &in_turn, |g, opponent| {
        let mut candidates = creatures_controlled_by(g, opponent);
        candidates.retain(|&c| g.chars(c).power <= power);
        let picked = choose::select(g, opponent, item.object, Purpose::Choose, candidates, select::creature_permanents(select::exactly(1)))?;
        chosen.extend(picked);
        Ok(())
    })?;
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|c| !chosen.contains(c)).collect();
    g.exile_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_each_creature_no_player_chose),
    ..oracle::SCULPTED_SUNBURST
};
