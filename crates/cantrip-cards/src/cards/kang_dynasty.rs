use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, delayed, effects, goad, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "For each opponent, tap up to one target creature that player controls. Goad those creatures. Until your next turn, whenever any of
/// those creatures deals combat damage to a player, draw a card." (CR 603.7b-e): each creature is watched by a delayed ability of its own
/// (the card's delayed ability 0), so two of them dealing damage at once are two draws.
fn tap_goad_and_watch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    goad::tap_and_goad_targets(g, item)?;
    for creature in creatures {
        delayed::until_your_next_turn_watching(g, item, 0, creature);
    }
    Ok(())
}

/// "Target creature you control gets +1/+1 until end of turn for each card in your hand and can't be blocked this turn." (CR 611.2a,
/// 509.1b, 608.2h): the count is of your hand as the ability resolves. Both halves act on the same target: nothing if it is no
/// longer a legal target as the ability resolves (CR 608.2b).
fn pump_for_hand_and_unblockable(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cards_in_hand(g, item.controller) as i32;
    g.one_instruction(&mut |g| {
        if let Some(creature) = targets::object(g, item, 0) {
            pump(g, item.object, creature, x, x);
        }
        effects::target_creature_cant_be_blocked_this_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, tap_goad_and_watch, "I \u{2014} For each opponent, tap up to one target creature that player controls. Goad those creatures. Until your next turn, whenever any of those creatures deals combat damage to a player, draw a card.")
            .targets(&[targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT]),
        chapter(2, tap_goad_and_watch, "II \u{2014} For each opponent, tap up to one target creature that player controls. Goad those creatures. Until your next turn, whenever any of those creatures deals combat damage to a player, draw a card.")
            .targets(&[targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT]),
        chapter(3, pump_for_hand_and_unblockable, "III \u{2014} Target creature you control gets +1/+1 until end of turn for each card in your hand and can't be blocked this turn.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| effects::draw(g, item, 1),
        "Whenever any of those creatures deals combat damage to a player, draw a card.",
    )],
    ..oracle::KANG_DYNASTY
};
