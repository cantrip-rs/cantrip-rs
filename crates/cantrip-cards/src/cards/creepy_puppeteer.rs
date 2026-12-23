use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("BecomeBasePt", "have that creature's base power and toughness become 4/3 until end of turn?", "", "Become 4/3", "Don't");

/// The other creature its controller attacked with this combat, if that was exactly one (CR 508.1): declared as an attacker, so one
/// put onto the battlefield attacking is not counted (CR 508.4), and one that has left combat since still is. The history leaves out
/// the declaration being judged as the ability triggers; every creature attacking then was just declared.
fn the_one_other_attacker(q: &dyn Query, source: ObjectId) -> Option<ObjectId> {
    let this_combat = history::this_combat(q);
    let declared: Vec<ObjectId> = if this_combat.iter().any(|r| matches!(r.event, Event::AttackersDeclared { .. })) {
        this_combat
            .iter()
            .filter_map(|r| match r.event {
                Event::Attacks { attacker, .. } => Some(attacker),
                _ => None,
            })
            .collect()
    } else {
        q.state().attackers.iter().map(|a| a.id).collect()
    };
    let mut others = declared.into_iter().filter(|&id| id != source);
    others.next().filter(|_| others.next().is_none())
}

/// "If you attacked with exactly one other creature this combat": an intervening "if" (CR 603.4), asked as the ability triggers and
/// as it resolves.
fn attacked_with_exactly_one_other(q: &dyn Query, asker: &Asker) -> bool {
    the_one_other_attacker(q, asker.source).is_some()
}

/// "You may have that creature's base power and toughness become 4/3 until end of turn" (CR 613.4b, 611.2a): chosen as the ability
/// resolves; counters and pumps still apply to the new base (CR 613.4c). A creature that has left the battlefield is not asked about.
fn that_creature_becomes_four_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = the_one_other_attacker(g, item.object).filter(|&id| g.is_on_battlefield(id)) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_effect(item.object, creature, EffectKind::SetPt(4, 3), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        that_creature_becomes_four_three,
        "Whenever this creature attacks, if you attacked with exactly one other creature this combat, you may have that creature's base power and toughness become 4/3 until end of turn.",
    )
    .condition(attacked_with_exactly_one_other)],
    ..oracle::CREEPY_PUPPETEER
};
