use cantrip_api::*;
use cantrip_mechanics::vote;
use cantrip_oracle as oracle;

/// "For each vote an opponent received, Mob Verdict deals 2 damage to that player and each creature that player controls. For
/// each vote you received, draw a card." All of the damage is dealt at once.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let votes = vote::secretly_for_players(g, item, true)?;
    let received = |player: PlayerId| count_u32(votes.iter().filter(|&&voted_for| voted_for == player).count());
    let mut damage: Vec<(ObjectId, Target, u32)> = Vec::new();
    for opponent in g.state().opponents(you) {
        let amount = 2 * received(opponent);
        damage.push((item.object, Target::Player(opponent), amount));
        let creatures = g.permanents_of(opponent).into_iter().filter(|&id| g.chars(id).is(CardType::Creature));
        damage.extend(creatures.map(|creature| (item.object, Target::Object(creature), amount)));
    }
    g.damage_together(&damage);
    g.draw(you, received(you));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MOB_VERDICT };
