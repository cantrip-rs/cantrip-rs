use cantrip_api::*;
use cantrip_mechanics::{choose, players, select};
use cantrip_oracle as oracle;

/// "Players can't cast creature or planeswalker spells until the end of your next turn" (CR 101.2, 601.3e, 611.2a): a rule that
/// names no player (`Target::None`) binds every player. It is judged of the spell as it would be cast.
fn creature_or_planeswalker_spells(q: &dyn Query, _: &Asker, _: Target, spell: ObjectId) -> bool {
    q.chars(spell).is(CardType::Creature) || q.chars(spell).is(CardType::Planeswalker)
}

/// "Each player chooses a creature or planeswalker they control, then sacrifices the rest" (CR 701.21a, 101.4): the choices are
/// made in turn order from the active player, each in view of the board as it is before anything is sacrificed; a player with one
/// such permanent has no choice, and one with none has nothing to keep. Every creature or planeswalker not kept is then sacrificed
/// at once. The rule against casting creature or planeswalker spells lasts until the end of the caster's next turn (CR 611.2a).
fn each_player_keeps_one_creature_or_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players_in_turn: Vec<PlayerId> = g.state().apnap().collect();
    let candidates: Vec<(PlayerId, Vec<ObjectId>)> = players_in_turn
        .iter()
        .map(|&p| {
            let mine = g
                .permanents_of(p)
                .into_iter()
                .filter(|&id| {
                    let c = g.chars(id);
                    c.is(CardType::Creature) || c.is(CardType::Planeswalker)
                })
                .collect();
            (p, mine)
        })
        .collect();
    let mut kept: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &players_in_turn, |g, who| {
        let mine: Vec<ObjectId> = candidates.iter().find(|(p, _)| *p == who).map(|(_, ids)| ids.clone()).unwrap_or_default();
        if mine.len() <= 1 {
            kept.extend(mine);
        } else if let Some(&pick) = choose::select(g, who, item.object, Purpose::Sacrifice, mine, select::Selection::of(select::exactly(1), &[select::PERMANENT_CARD]))?.first() {
            kept.push(pick);
        }
        Ok(())
    })?;
    let sacrifices: Vec<(PlayerId, ObjectId)> = candidates
        .iter()
        .flat_map(|(p, ids)| ids.iter().filter(|id| !kept.contains(id)).map(move |&id| (*p, id)))
        .collect();
    g.sacrifice_each(&sacrifices);
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfNextTurnOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_player_keeps_one_creature_or_planeswalker),
    lasting_rules: &[LastingRule {
        text: "Players can't cast creature or planeswalker spells until the end of your next turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: creature_or_planeswalker_spells,
    }],
    ..oracle::SINGLE_COMBAT
};
