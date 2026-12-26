use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, targets, triggers};
use cantrip_oracle as oracle;

/// "It deals damage equal to its power to each opponent" (CR 120.3, 608.2h): the Skitterspike is the source, at the power it last
/// had on the battlefield if it has left (CR 113.7a); one with no power deals none. Every opponent is dealt it together (CR 120.2).
fn deals_damage_equal_to_its_power_to_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(g, item.object).max(0) as u32;
    effects::damage_each_opponent(g, item, power);
    Ok(())
}

/// "Whenever this creature attacks, blocks, or becomes the target of a spell" (CR 603.2): one triggered ability with three events.
fn attacks_blocks_or_becomes_the_target_of_a_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_attacks_or_blocks(q, source, event).or_else(|| triggers::this_becomes_the_target_of_a_spell(q, source, event))
}

const TRIGGER: &str = "Whenever this creature attacks, blocks, or becomes the target of a spell, it deals damage equal to its power to each opponent.";
const MONSTROSITY: &str = "{5}: Monstrosity 5. (If this creature isn't monstrous, put five +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(
                EventMask(EventMask::ATTACKS.0 | EventMask::BLOCKS.0 | EventMask::BECAME_TARGET.0),
                attacks_blocks_or_becomes_the_target_of_a_spell,
            ),
            deals_damage_equal_to_its_power_to_each_opponent,
            TRIGGER,
        ),
        ability(cost("{5}"), monstrosity::monstrosity_of_this::<5>, MONSTROSITY),
    ],
    ..oracle::GIGGLING_SKITTERSPIKE
};
