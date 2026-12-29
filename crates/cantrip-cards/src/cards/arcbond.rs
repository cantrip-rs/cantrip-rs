use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, triggers};
use cantrip_oracle as oracle;

/// "It deals that much damage to each other creature and each player" (CR 120.3, 608.2h, the rulings): the watched creature is
/// the source (its lifelink and deathtouch count, and it isn't combat damage), as it last existed if it has left (CR 113.7a),
/// lethally damaged included; the amount is all dealt to it at once. One event.
fn it_deals_that_much_to_each_other_creature_and_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let amount = item.matched_damage_amount();
    let mut hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .filter(|&&other| other != creature && g.chars(other).is(CardType::Creature))
        .map(|&other| (creature, Target::Object(other), amount))
        .collect();
    hits.extend(g.state().apnap().map(|p| (creature, Target::Player(p), amount)));
    g.damage_together(&hits);
    Ok(())
}

/// "Choose target creature. Whenever that creature is dealt damage this turn, ..." (CR 603.7b): a delayed triggered ability
/// watching that creature until end of turn.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], delayed::this_turn_watching_target_0),
    delayed: &[triggered(
        triggers::THIS_DEALT_DAMAGE,
        it_deals_that_much_to_each_other_creature_and_each_player,
        "Whenever that creature is dealt damage this turn, it deals that much damage to each other creature and each player.",
    )
    .damage_amount()],
    ..oracle::ARCBOND
};
