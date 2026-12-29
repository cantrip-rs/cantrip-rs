use cantrip_api::*;
use cantrip_mechanics::{choose, counters, players, select, triggers};
use cantrip_oracle as oracle;

/// The creatures of the player who took the counters, the rule's fixed number (`Query::replacement_value`; its `about` is the
/// player protected), as the rule is read (CR 611.2c): later ones too.
fn that_players_creatures(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && u32::from(q.controller(id).0) == q.replacement_value()
}

/// "Each player may put two +1/+1 counters on a creature they control. If a player does, creatures that player controls can't
/// attack you or planeswalkers you control until your next turn." (CR 101.4, 608.2c, 611.2c): each player in turn order from this
/// creature's controller chooses up to one creature they control that can have the counters, none included, not targeting; then
/// all the counters are put on at once, and each player who got them gets the restriction.
fn each_player_may_take_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    let mut puts = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let creatures: Vec<ObjectId> = g
            .permanents_of(player)
            .into_iter()
            .filter(|&id| g.chars(id).is(CardType::Creature) && !g.counters_banned(id, player, CounterKind::PlusOne))
            .collect();
        let picked = choose::select(
            g,
            player,
            item.object,
            Purpose::PutCounters(CounterKind::PlusOne, 2),
            creatures,
            select::cards(select::up_to(1)).called("creature"),
        )?;
        puts.extend(picked.first().map(|&creature| (player, creature, CounterKind::PlusOne, 2)));
        Ok(())
    })?;
    let grown = counters::put_and_say_on_which(g, &puts);
    g.end_sentence();
    let did: Vec<PlayerId> = puts.iter().filter(|p| grown.contains(&p.1)).map(|p| p.0).collect();
    instruction(g, |g| {
        for player in did {
            let you = Target::Player(item.controller);
            g.add_lasting_rule_with_value(item, 0, you, u32::from(player.0), Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        each_player_may_take_counters,
        "At the beginning of your upkeep, each player may put two +1/+1 counters on a creature they control. If a player does, creatures that player controls can't attack you or planeswalkers you control until your next turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "They can't attack you or planeswalkers you control until your next turn.",
        rule: LastingRuleKind::CantAttackYouOrPlaneswalkers,
        applies: that_players_creatures,
    }],
    ..oracle::ORZHOV_ADVOKIST
};
