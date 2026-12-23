use cantrip_api::*;
use cantrip_mechanics::{history, players, triggers};
use cantrip_oracle as oracle;

const PAY_TO_DESTROY: Question = Question::new(
    "PayGiantAlbatross",
    "pay {cost} to destroy each creature that dealt damage to this creature this turn?",
    "",
    "Pay {cost}",
    "Don't pay",
);

const PAY_LIFE_TO_SAVE: Question = Question::new(
    "PayLifeToSave",
    "pay {cost} so {subject} isn't destroyed?",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// "When this creature dies, you may pay {1}{U}. If you do, for each creature that dealt damage to this creature this turn, destroy that
/// creature unless its controller pays 2 life. A creature destroyed this way can't be regenerated." (CR 118.12, 118.12a): each
/// creature on the battlefield that dealt damage this turn to the object that died, in combat or not (one that has left is another
/// object, CR 400.7). In turn order, each controller chooses for each of their creatures, and then those not paid for are destroyed
/// together (CR 608.2f). Life a player doesn't have can't be paid (CR 119.4).
fn pay_to_destroy_damage_dealers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{U}"), &PAY_TO_DESTROY)? {
        return Ok(());
    }
    let dealers: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && history::was_dealt_damage_by_this_turn(g.history(), item.object, id))
        .collect();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut unpaid: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        for &creature in &dealers {
            if g.controller(creature) == player
                && !g.may_pay(g.item_asker(item, player), creature, Cost::pay_life(2), &PAY_LIFE_TO_SAVE)?
            {
                unpaid.push(creature);
            }
        }
        Ok(())
    })?;
    g.destroy_all_no_regen(&unpaid);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        pay_to_destroy_damage_dealers,
        "When this creature dies, you may pay {1}{U}. If you do, for each creature that dealt damage to this creature this turn, destroy that creature unless its controller pays 2 life. A creature destroyed this way can't be regenerated.",
    )],
    ..oracle::GIANT_ALBATROSS
};
