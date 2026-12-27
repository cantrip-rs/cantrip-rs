use cantrip_api::*;
use cantrip_mechanics::{flashback, targets};
use cantrip_oracle as oracle;

/// "Until your next turn, creatures target player controls have base power and toughness 1/1" (CR 613.4b, 611.2a): the creatures
/// that player controls as this resolves and no other (CR 611.2c), whatever sizes them later counted on top.
fn their_creatures_are_1_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::SetPt(1, 1), Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], their_creatures_are_1_1),
    ways: &[flashback::way(cost("{3}{U}"), "Flashback {3}{U}")],
    ..oracle::MASS_DIMINISH
};
