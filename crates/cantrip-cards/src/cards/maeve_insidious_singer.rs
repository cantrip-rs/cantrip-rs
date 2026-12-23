use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, goad, targets};
use cantrip_oracle as oracle;

/// "{2}{U}: Goad target creature. Whenever that creature attacks one of your opponents this turn, you draw a card." (CR 701.15a,
/// 603.7b): the creature is goaded by the controller until their next turn (`goad::goad`), then the delayed ability 0 watches that
/// creature for the rest of this turn (`delayed::this_turn_watching`, the card's delayed ability). An illegal target does neither.
fn goad_and_watch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    goad::goad(g, item, creature);
    delayed::this_turn_watching(g, item, creature);
    Ok(())
}

/// "Whenever that creature attacks one of your opponents this turn": the watched creature (the delayed trigger's source for this
/// match, as Okoye's is) attacks a player the ability's controller considers an opponent. An attack on a planeswalker is not an attack
/// on a player and does not count.
fn attacks_one_of_your_opponents(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if *attacker == me.source && q.state().opponents(me.controller).any(|o| o == *p) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "you draw a card": the controller of the delayed ability, Maeve's controller when she made it (CR 603.7d).
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{U}"), goad_and_watch, "{2}{U}: Goad target creature. Whenever that creature attacks one of your opponents this turn, you draw a card.")
        .targets(&[targets::CREATURE])],
    delayed: &[triggered(when_asked(EventMask::ATTACKS, attacks_one_of_your_opponents), draw_a_card, "Whenever that creature attacks one of your opponents this turn, you draw a card.")],
    ..oracle::MAEVE_INSIDIOUS_SINGER
};
