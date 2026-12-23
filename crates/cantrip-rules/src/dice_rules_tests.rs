//! Dice rolled with one more and the lowest ignored (CR 706.6), over a test card with Wyll, Blade of Frontiers's rule.

use crate::{Cx, Frame, FrameKind, Game, Setup};
use cantrip_api::*;

/// "If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest roll."
fn you_roll(_: &dyn Query, me: &Asker, player: PlayerId) -> bool {
    player == me.controller
}

static DICE: CardDef = CardDef { name: "Dice Test Relic", types: TypeSet::of(&[CardType::Artifact]), dice_rules: &[you_roll], ..CardDef::BLANK };

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// Rolls a six-sided die for `player` with `relics` Relics on `YOU`'s battlefield and the dice forced to show `faces`; the roll,
/// and every die the history has.
fn roll(relics: usize, player: PlayerId, faces: &[u8], modifier: i32) -> (Roll, Vec<Event>) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&DICE])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    for _ in 0..relics {
        let id = game.state.push_obj(Obj::new(table.id_of(&DICE), YOU, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
    }
    game.state.see_statics();
    game.state.force_rolls(faces);
    game.state.frame_push(Frame::new(FrameKind::Settle));
    let frame = game.state.agenda.len() - 1;
    let mut cx = Cx { g: &mut game, frame, cursor: 0, mana_source: None, entering: None, damage: None, lineage: Vec::new(), asked_at: None, doer: None, producing: None, reached: None };
    let rolled = cantrip_api::Game::roll_die_modified(&mut cx, player, 6, modifier);
    let dice = cx.g.log.iter().map(|r| r.event).filter(|e| matches!(e, Event::DieRolled { .. })).collect();
    (rolled, dice)
}

/// The lower of the two dice never happened, whichever was rolled first: the history has one die. A modifier is added to the
/// die that counts (CR 706.4).
#[test]
fn the_lowest_of_two_dice_is_ignored_and_not_recorded() {
    for faces in [[2, 5], [5, 2]] {
        let (rolled, dice) = roll(1, YOU, &faces, 3);
        assert_eq!((rolled.natural, rolled.result), (5, 8));
        assert_eq!(dice, vec![Event::DieRolled { player: YOU, sides: 6, natural: 5, result: 8 }]);
    }
}

/// Two such abilities each add a die and each ignore the lowest left.
#[test]
fn two_of_them_roll_three_dice_and_keep_the_highest() {
    let (rolled, dice) = roll(2, YOU, &[2, 6, 4], 0);
    assert_eq!(rolled.natural, 6);
    assert_eq!(dice.len(), 1);
}

/// An opponent's roll, and a roll with none of them on the battlefield, is the one die as it falls.
#[test]
fn another_players_roll_is_one_die() {
    assert_eq!(roll(1, THEM, &[2, 5], 0).0.natural, 2);
    assert_eq!(roll(0, YOU, &[2, 5], 0).0.natural, 2);
}
