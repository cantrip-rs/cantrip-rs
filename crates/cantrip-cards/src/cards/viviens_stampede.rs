use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, melee};
use cantrip_oracle as oracle;

/// "At the beginning of the next main phase this turn" (CR 505.1): of either kind, whoever's turn it is.
fn a_main_phase_begins(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::PrecombatMain | Step::PostcombatMain, .. } => Fired::PLAIN,
        _ => None,
    }
}

/// "Draw a card for each player who was dealt combat damage this turn." (CR 120.2a, 608.2h): counted as this resolves, you and a player
/// who has left the game since among them.
fn draw_for_each_player_hit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hit = g.state().seats().filter(|&p| g.history().damage_dealt().any(|d| d.target == Target::Player(p) && d.combat)).count();
    effects::draw(g, item, hit as u32)
}

/// "Each creature you control gains vigilance, trample, and melee until end of turn." (CR 611.2c, 702.121a): the creatures you control as
/// this resolves. "At the beginning of the next main phase this turn, ..." is one delayed trigger (CR 603.7b).
fn stampede(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let keywords = Keywords::of(&[Keyword::Vigilance, Keyword::Trample]);
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::AddKeywords(keywords), Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    delayed::next_this_turn(g, item, 1, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], stampede),
    delayed: &[
        melee::TRIGGER,
        triggered(
            when_asked(EventMask::STEP_BEGAN, a_main_phase_begins),
            draw_for_each_player_hit,
            "At the beginning of the next main phase this turn, draw a card for each player who was dealt combat damage this turn.",
        ),
    ],
    ..oracle::VIVIENS_STAMPEDE
};
