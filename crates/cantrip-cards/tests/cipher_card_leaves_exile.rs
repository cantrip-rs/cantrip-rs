//! Cipher lasts only while the encoded card stays in exile (CR 702.99c): once it has left, the creature has lost the ability, and
//! one that had already triggered copies nothing. No card in the set takes an encoded card out of exile, so no scenario shows it.
use cantrip_api::*;
use cantrip_engine::{card, cards, Game, Setup};
use cantrip_state::{Frame, FrameKind, Span, INLINE_TARGETS};

const YOU: PlayerId = PlayerId(0);

/// Shadow Slice encoded on Llanowar Elves, and gone back to its owner's hand if `left`; the card is the object it was in exile.
fn encoded(left: bool) -> (Game, ObjectId) {
    let mut game = Game::new(cards(), &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    let slice = card("Shadow Slice").unwrap();
    let mut put = |name: &str, zone: Zone| {
        let id = game.state.push_obj(Obj::new(card(name).unwrap(), YOU, zone));
        game.state.zone_push(zone, id);
        id
    };
    let (elves, exiled) = (put("Llanowar Elves", Zone::BATTLEFIELD), put("Shadow Slice", Zone::exile(YOU)));
    let link = ExileLink::new(Linked { object: elves, text: slice, acquired: Acquired::OWN }, Zone::hand(YOU), false);
    game.state.update_obj(exiled, |o| o.exiled = Some(ExileLink { encoded: true, ..link }));
    if left {
        let hand = Zone::hand(YOU);
        assert!(game.state.zone_remove(Zone::exile(YOU), exiled));
        let returned = game.state.push_obj(Obj::new(slice, YOU, hand));
        game.state.zone_push(hand, returned);
        game.state.update_obj(exiled, |o| o.became = Some(returned));
    }
    game.state.see_statics();
    (game, elves)
}

#[test]
fn the_creature_has_the_ability_only_while_the_card_is_in_exile() {
    let trigger = AbilityRef::delayed(card("Shadow Slice").unwrap(), 0);
    let has = |left| {
        let (game, elves) = encoded(left);
        game.chars(elves).abilities.contains(&Some(trigger))
    };
    assert!(has(false));
    assert!(!has(true));
}

#[test]
fn an_ability_that_had_triggered_offers_no_copy_once_the_card_has_left() {
    let offered = |left| {
        let (mut game, elves) = encoded(left);
        let item = StackItem { chosen: None, event_amount: None,
            kind: StackKind::Triggered, object: elves,
            ability: AbilityRef::delayed(card("Shadow Slice").unwrap(), 0), controller: YOU,
            inline_targets: [Target::None; INLINE_TARGETS], target_count: 0, inline_spec_of: [0; INLINE_TARGETS],
            x: 0, kicked: 0, counted: 0, paid: 0, modes: 0, way: 0, choice: 0,
            subject: Target::None, data: [0, 0], members: Span::default(), serial: 0,
            gift: None, shares: StackItem::NO_SHARES, slot_players: StackItem::NO_SHARES, opponent_choosing: None, target_check: Default::default(), spill: 0, exile_instead: ExileInsteads::NONE,
            flashback: false, attacking: false, since: 0, tapped_since: 0, copied: false, cast_known: u32::MAX,
            acquired: Acquired::OWN, instance: AbilityAcquisition::OWN, words: Words::NONE,
        };
        game.state.stack_push(item);
        let serial = game.state.stack.last().unwrap().serial;
        game.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
        game.run();
        game.pending().is_some_and(|r| matches!(r.kind, RequestKind::May { purpose: Purpose::CastCopyFree, .. }))
    };
    assert!(offered(false));
    assert!(!offered(true));
}
