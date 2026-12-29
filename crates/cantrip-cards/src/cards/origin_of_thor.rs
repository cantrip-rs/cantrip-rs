use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, fight, targets, triggers};
use cantrip_oracle as oracle;

/// Chapter I: "You may discard a card. If you do, draw two cards." (CR 118.12: the draw follows the choice to discard.)
fn discard_to_draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_discard_to_draw(g, item, 2)
}

/// Chapter III: "Target creature you control deals damage equal to its power to each opponent." The creature is the source
/// (CR 120.1); its power is read as the ability resolves, a power of 0 or less dealing none (CR 107.1b, 120.8). Every opponent
/// is dealt that much in one damage event (CR 120.4). With the creature gone, nothing is dealt (CR 608.2b).
fn creature_deals_its_power_to_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = fight::damage_equal_to_power(g, creature);
    let hits: Vec<(ObjectId, Target, u32)> =
        g.state().opponents(item.controller).map(|p| (creature, Target::Player(p), power)).collect();
    g.damage_together(&hits);
    Ok(())
}

/// Chapter II: sets up the delayed ability, which lasts for the rest of this turn (CR 603.7b).
fn whenever_you_cast_a_spell_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, discard_to_draw_two, "I \u{2014} You may discard a card. If you do, draw two cards."),
        chapter(2, whenever_you_cast_a_spell_this_turn, "II \u{2014} Whenever you cast a spell this turn, put a +1/+1 counter on target creature you control."),
        chapter(3, creature_deals_its_power_to_each_opponent, "III \u{2014} Target creature you control deals damage equal to its power to each opponent.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    delayed: &[triggered(triggers::YOU_CAST_A_SPELL, effects::plus_one_counter_on_target, "Whenever you cast a spell this turn, put a +1/+1 counter on target creature you control.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::ORIGIN_OF_THOR
};
