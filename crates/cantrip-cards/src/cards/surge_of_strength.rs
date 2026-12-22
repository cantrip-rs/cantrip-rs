use cantrip_api::*;
use cantrip_mechanics::{pump, targets, trample_until_end_of_turn};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, discard a red or green card." A card is red or green if it has either color; the spell
/// is not in hand when the cost is paid (CR 601.2a), so it can't be the card discarded.
fn red_or_green_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Red)) || q.chars(id).colors.has(q.words(asker.source).color(Color::Green))
}

/// "Target creature gains trample and gets +X/+0 until end of turn, where X is that creature's mana value." X is the target's mana
/// value as the spell resolves (CR 608.2h).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(creature) as i32;
    instruction(g, |g| {
        trample_until_end_of_turn(g, item.object, creature);
        pump(g, item.object, creature, x, 0);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    // As an additional cost to cast this spell, discard a red or green card (CR 118.8, 601.2b).
    additional_cost: Some(discard(1, red_or_green_card)),
    ..oracle::SURGE_OF_STRENGTH
};
