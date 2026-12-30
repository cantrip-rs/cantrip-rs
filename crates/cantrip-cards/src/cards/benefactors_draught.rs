use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls blocks" (CR 509.3a): once for each creature declared as a blocker that an opponent of
/// the spell's controller controls.
fn an_opponents_creature_blocks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::a_creature_blocks(q, me, event)?;
    let blocker = fired.subject.object()?;
    q.state().opponents(me.controller).any(|p| p == q.controller(blocker)).then_some(fired)
}

/// "Untap all creatures. Until end of turn, whenever a creature an opponent controls blocks, draw a card." and "Draw a card." (CR
/// 701.26b, 603.7): each Benefactor's Draught makes its own delayed trigger (the ruling).
fn draught(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    g.untap_together(&creatures);
    g.end_sentence();
    delayed::this_turn(g, item, item.object);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draught),
    delayed: &[triggered(
        when_asked(EventMask::BLOCKS, an_opponents_creature_blocks),
        effects::draw_a_card,
        "Until end of turn, whenever a creature an opponent controls blocks, draw a card.",
    )],
    ..oracle::BENEFACTORS_DRAUGHT
};
