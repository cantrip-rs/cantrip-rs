use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Target opponent chooses a creature they control. Destroy that creature." (CR 608.2d, 701.8a): the opponent is asked only when they
/// control more than one creature (a sole creature is the one chosen, with no question); with none there is nothing to destroy.
fn target_opponent_chooses_a_creature_destroy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(opponent).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = if creatures.len() > 1 {
        choose::select(g, opponent, item.object, Purpose::Choose, creatures, select::creature_cards(select::exactly(1)))?.first().copied()
    } else {
        creatures.first().copied()
    };
    if let Some(creature) = chosen {
        g.destroy(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], target_opponent_chooses_a_creature_destroy_it),
    ..oracle::IMPERIAL_EDICT
};
