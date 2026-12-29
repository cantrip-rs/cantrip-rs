use cantrip_api::*;
use cantrip_mechanics::{ascend, each_opponent_sacrifices, half_chosen_to_sacrifice, players};
use cantrip_oracle as oracle;

/// "Ascend. Each opponent sacrifices a creature of their choice. If you have the city's blessing, instead each opponent sacrifices half
/// the creatures they control of their choice, rounded up." (CR 702.131a, 701.21a, 107.1a) The blessing ascend gives as this resolves
/// counts for the last sentence (CR 608.2c). Each opponent chooses in turn order, knowing the choices before theirs, and all those
/// creatures are sacrificed together (CR 101.4, the ruling).
fn vonas_hunger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !ascend::ascend(g, item) {
        return each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature));
    }
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, who| {
        let creatures: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        chosen.extend(half_chosen_to_sacrifice(g, who, item.object, creatures, true)?.into_iter().map(|id| (who, id)));
        Ok(())
    })?;
    g.sacrifice_each(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], vonas_hunger),
    ..oracle::VONAS_HUNGER
};
