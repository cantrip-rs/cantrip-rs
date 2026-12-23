use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// ETB: "suspect target creature an opponent controls" (CR 701.60a), and "as long as this enchantment remains on the battlefield,
/// that creature is also goaded" (CR 701.15a): a goad from this enchantment, lasting `WhileSourceOnBattlefield` (CR 611.2b). It is
/// added directly rather than through `goad::goad_for`: a goad the same player already has that ends sooner must not stop this one
/// from lasting, and `goad_for` would take it as "already goaded" (CR 701.15d). Nothing happens if the target is no longer legal (CR 608.2b).
fn suspect_and_goad_while_on_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.suspect(creature);
        g.add_effect(item.object, creature, EffectKind::Goaded, Duration::WhileSourceOnBattlefield);
    });
    Ok(())
}

/// Intervening "if" (CR 603.4): "if two or more players have lost the game" (CR 104.3), checked as the trigger goes on the stack and
/// again as it resolves. A player who has lost is no longer in the game (CR 800.4a), so the count is of the players marked lost.
fn two_or_more_players_have_lost(q: &dyn Query, _: &Asker) -> bool {
    q.state().players.iter().filter(|p| p.lost).count() >= 2
}

/// "Gain control of all goaded and/or suspected creatures until end of turn. Untap them. They gain haste until end of turn." The
/// creatures are those on the battlefield, under whoever controls them, that are goaded (by anyone, CR 701.15a) or suspected (CR
/// 701.60a), judged as this resolves (CR 608.2b). They change control together (CR 608.2c, 603.2c), until end of turn (CR 611.2a).
fn gain_control_of_goaded_and_suspected(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && (g.is_suspected(id) || !g.goaders(id).is_empty()))
        .collect();
    g.gain_control_of_all(item.object, &creatures, item.controller, Duration::EndOfTurn);
    instruction(g, |g| {
        for &creature in &creatures {
            g.untap(creature);
        }
    });
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &creatures {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Haste);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            suspect_and_goad_while_on_battlefield,
            "When this enchantment enters, suspect target creature an opponent controls. As long as this enchantment remains on the battlefield, that creature is also goaded.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            gain_control_of_goaded_and_suspected,
            "At the beginning of combat on your turn, if two or more players have lost the game, gain control of all goaded and/or suspected creatures until end of turn. Untap them. They gain haste until end of turn.",
        )
        .condition(two_or_more_players_have_lost),
    ],
    ..oracle::HOT_PURSUIT
};
