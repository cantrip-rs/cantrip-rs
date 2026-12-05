use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "Whenever Kaalia attacks an opponent" (CR 508.1m, 603.2, 201.5): Kaalia itself declared as an attacker of a player who is
/// an opponent of its controller; an attack on a planeswalker or battle does not trigger it (the 2024-06-07 ruling). The
/// player attacked is the subject, "that opponent" as the ability resolves.
fn attacks_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. }
            if *attacker == me.source && q.state().opponents(me.controller).any(|o| o == *p) =>
        {
            Fired::about(Target::Player(*p))
        }
        _ => None,
    }
}

/// "An Angel, Demon, or Dragon creature card" (CR 205.3m, 612.2): a card with any of the three creature types, each read
/// through the words of Kaalia's text, judged as it is in the hand - a changeling card is every creature type there too
/// (CR 702.73a). That it is a creature card is `select::CREATURE`'s.
fn angel_demon_or_dragon(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let words = q.words(choice.source);
    let types = [words.subtype(Subtype::Angel), words.subtype(Subtype::Demon), words.subtype(Subtype::Dragon)];
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        types.iter().any(|&t| chars.has_subtype(t))
    })
}

const ANGEL_DEMON_OR_DRAGON_CREATURE_CARD: Selection = Selection::of(
    select::up_to(1),
    &[select::CREATURE, select::part(&(angel_demon_or_dragon as SelectFn), 0, "")],
)
.called("Angel, Demon, or Dragon creature");

/// "You may put an Angel, Demon, or Dragon creature card from your hand onto the battlefield tapped and attacking that
/// opponent." (CR 608.2d, 508.4). The choice is over the whole hand, asked whenever it holds a card, so being asked tells
/// the other players nothing of what is in it (CR 400.2); choosing none is declining. The card enters attacking the
/// opponent Kaalia attacked, whatever Kaalia attacks by then (the rulings); it was never declared as an attacker, so
/// "whenever ... attacks" abilities do not see it, and what restricts declaring attackers does not apply (CR 508.4c). If
/// that opponent has left the game, the card is still put onto the battlefield tapped, and is no attacking creature (CR
/// 506.3c, 508.4a, the rulings).
fn put_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.subject.player() else { return Ok(()) };
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, hand, ANGEL_DEMON_OR_DRAGON_CREATURE_CARD)?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield_attacking(card, you, Target::Player(opponent), &[])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, attacks_an_opponent),
        put_attacking,
        "Whenever Kaalia attacks an opponent, you may put an Angel, Demon, or Dragon creature card from your hand onto the battlefield tapped and attacking that opponent.",
    )],
    ..oracle::KAALIA_OF_THE_VAST
};
