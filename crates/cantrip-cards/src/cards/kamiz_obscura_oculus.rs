use cantrip_api::*;
use cantrip_mechanics::{choose, connive, effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Target attacking creature can't be blocked this turn. It connives. Then choose another attacking creature with lesser power.
/// That creature gains double strike until end of turn." In that order (CR 608.2c). The second creature is no target: the ability's
/// controller chooses it as the ability resolves (CR 608.2d), whoever controls it, and must choose one if there is any. Lesser
/// is than the first creature's power then, a counter from the connive included, or as it last was if it has left the
/// battlefield (CR 608.2h).
fn sneak_connive_and_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(first) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_cant_be_blocked_this_turn(g, item)?;
    g.end_sentence();
    connive(g, first, item.object)?;
    let power = targets::power_or_last_known(g, first);
    let lesser: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != first && g.is_attacking(id) && g.chars(id).is(CardType::Creature) && g.chars(id).power.is_some_and(|p| p < power))
        .collect();
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, lesser, select::cards(select::exactly(1)).called("creature"))?;
    if let [creature] = chosen[..] {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::DoubleStrike);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        sneak_connive_and_double_strike,
        "Whenever you attack, target attacking creature can't be blocked this turn. It connives. Then choose another attacking creature with lesser power. That creature gains double strike until end of turn. (To have a creature connive, draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::KAMIZ_OBSCURA_OCULUS
};
