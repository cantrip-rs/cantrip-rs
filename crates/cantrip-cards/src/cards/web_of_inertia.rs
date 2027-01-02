use cantrip_api::*;
use cantrip_mechanics::{choose, combat, select, triggers};
use cantrip_oracle as oracle;

/// "That player may exile a card from their graveyard. If the player doesn't, creatures they control can't attack you this turn."
/// (CR 118.12, 508.1c, 611.2c): that player is the one whose turn it is. The rule is about the creatures they control as attackers
/// are declared, one that entered since included, and only attacks on you (the ruling: planeswalkers may still be attacked). With
/// an empty graveyard they can't, so nothing is asked.
fn exile_or_cant_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(they) = item.subject else { return Ok(()) };
    let graveyard = g.state().zone(Zone::graveyard(they)).to_vec();
    let chosen = choose::select(g, they, item.object, Purpose::Exile, graveyard, select::cards(select::up_to(1)))?;
    if g.exile_all(&chosen).is_empty() {
        g.add_lasting_rule(item, 0, Target::Player(item.controller), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_BEGINNING_OF_COMBAT,
        exile_or_cant_attack,
        "At the beginning of combat on each opponent's turn, that player may exile a card from their graveyard. If the player doesn't, creatures they control can't attack you this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "creatures they control can't attack you this turn.",
        rule: LastingRuleKind::CantAttackYou,
        applies: combat::creature_of_the_active_player,
    }],
    ..oracle::WEB_OF_INERTIA
};
