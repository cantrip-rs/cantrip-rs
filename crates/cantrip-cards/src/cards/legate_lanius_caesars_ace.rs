use cantrip_api::*;
use cantrip_mechanics::triggers::{AN_OPPONENT_SACRIFICES_A_CREATURE, THIS_ENTERS};
use cantrip_mechanics::{chosen_to_sacrifice, effects, players};
use cantrip_oracle as oracle;

/// "Decimate — When Legate Lanius enters, each opponent sacrifices a tenth of the creatures they control of their choice, rounded up"
/// (CR 107.1a, 701.21a, 101.4): one creature for one to ten of them, two for eleven to twenty (the 2024-03-08 ruling), a
/// creature that can't be sacrificed counted among them. Each opponent chooses in turn order, then all are sacrificed together.
fn each_opponent_sacrifices_a_tenth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, who| {
        let creatures: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        let tenth = creatures.len().div_ceil(10) as u32;
        chosen.extend(chosen_to_sacrifice(g, who, item.object, tenth, creatures)?.into_iter().map(|id| (who, id)));
        Ok(())
    })?;
    g.sacrifice_each(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            each_opponent_sacrifices_a_tenth,
            "Decimate — When Legate Lanius enters, each opponent sacrifices a tenth of the creatures they control of their choice, rounded up.",
        ),
        triggered(
            AN_OPPONENT_SACRIFICES_A_CREATURE,
            effects::plus_one_counter_on_this,
            "Whenever an opponent sacrifices a creature, put a +1/+1 counter on Legate Lanius.",
        ),
    ],
    ..oracle::LEGATE_LANIUS_CAESARS_ACE
};
