use cantrip_api::*;
use cantrip_mechanics::{history, tokens};
use cantrip_oracle as oracle;

/// The 1/1 green Snake creature token Cobra Trap makes.
pub static SNAKE_1_1: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Snake)
};

/// "Create four 1/1 green Snake creature tokens" (CR 111.1).
fn create_four_snakes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SNAKE_1_1, 4)?;
    Ok(())
}

/// "If a noncreature permanent under your control was destroyed this turn by a spell or ability an opponent controlled" (CR 118.9):
/// destroyed is only what an effect that uses the word "destroy" removed (CR 701.8b), never a sacrifice or an exile, and wherever
/// a replacement effect sent it instead of the graveyard. The permanent's types and controller are those it had as it left
/// (CR 608.2h).
fn an_opponent_destroyed_your_noncreature_permanent(q: &dyn Query, asker: &Asker) -> bool {
    let left = EventQuery::kind(EventMask::ZONE_CHANGE).from(ZoneKind::Battlefield).this_turn();
    q.history().select(left).any(|r| {
        let Event::ZoneChange { old, reason: ZoneReason::Destroy | ZoneReason::DestroyNoRegen, .. } = r.event else { return false };
        q.state().last_known(old).is_some_and(|was| was.controller == asker.controller && !was.types.has(CardType::Creature))
            && history::by_a_spell_or_ability_an_opponent_controlled(q, r.cause, asker.controller)
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_four_snakes),
    ways: &[way(cost("{G}"), ZoneKind::Hand, "Pay {G}").condition(an_opponent_destroyed_your_noncreature_permanent)],
    ..oracle::COBRA_TRAP
};

pub static EXTRA: &[&CardDef] = &[&SNAKE_1_1];
