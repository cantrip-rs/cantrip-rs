//! A replacement effect that has an arriving permanent enter the battlefield attacking (CR 614.1c, 508.4), over test cards,
//! as Kira Nerys, Firebrand's says: the permanent joins the combat as it arrives, tapped as the replacement says and attacking
//! what its controller chooses among what it could attack, unless the instruction putting it there names what it attacks (CR
//! 508.4e).

use crate::ops;
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// "If a creature you control would enter while you control an attacking creature, instead it enters tapped and attacking."
fn your_creature_enters_while_attacking(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature))
        && q.state().battlefield().iter().any(|&id| q.controller(id) == asker.controller && q.is_attacking(id))
}

fn enters_tapped_and_attacking(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.tapped = true;
        z.attacking = true;
    }
}

static FIREBRAND: CardDef = CardDef {
    name: "Attacking Entry Test Firebrand",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(3),
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        your_creature_enters_while_attacking,
        enters_tapped_and_attacking,
        "it enters tapped and attacking while you control an attacking creature",
    )],
    ..CardDef::BLANK
};
static FOOTMAN: CardDef = CardDef {
    name: "Attacking Entry Test Footman",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..CardDef::BLANK
};
static WALKER: CardDef = CardDef {
    name: "Attacking Entry Test Walker",
    types: TypeSet::of(&[CardType::Planeswalker]),
    loyalty: Some(3),
    ..CardDef::BLANK
};

fn put(game: &mut Game, table: &CardTable, def: &'static CardDef, zone: Zone, controller: PlayerId) -> ObjectId {
    let id = game.state.push_obj(Obj::new(table.id_of(def), controller, zone));
    let timestamp = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = timestamp);
    game.state.zone_push(zone, id);
    game.state.see_statics();
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// Player 0's turn in the declare attackers step, a Footman attacking player 1, the Firebrand beside it on the battlefield.
/// The card `entering` is put onto the battlefield from player 0's hand by the tests.
fn game(entering: &'static CardDef) -> (Game, &'static CardTable, ObjectId) {
    game_with_seats(entering, 2)
}

fn game_with_seats(entering: &'static CardDef, seats: usize) -> (Game, &'static CardTable, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FIREBRAND, &FOOTMAN, &WALKER, entering])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(); seats], ..Default::default() });
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::DeclareAttackers);
        t.attacked = true;
    });
    put(&mut game, table, &FIREBRAND, Zone::BATTLEFIELD, YOU);
    let already = put(&mut game, table, &FOOTMAN, Zone::BATTLEFIELD, YOU);
    game.state.set_attackers(vec![Attacker::new(already, Target::Player(THEM), THEM, TypeSet::NONE)]);
    let hand = put(&mut game, table, entering, Zone::hand(YOU), YOU);
    (game, table, hand)
}

#[test]
fn a_creature_a_replacement_has_arrive_attacking_joins_the_combat() {
    let (mut game, _, hand) = game(&FOOTMAN);
    let made = {
        let mut cx = cx(&mut game);
        ops::put_onto_battlefield_with(&mut cx, &[(hand, YOU, false)], ZoneReason::Other, &[]).expect("nothing is asked")[0]
    };
    assert!(game.state.obj(made).tapped, "the replacement's \"tapped\" is the arrival's too");
    let attacking: Vec<Attacker> = game.state.attackers.iter().copied().filter(|a| a.id == made).collect();
    assert_eq!(attacking.len(), 1, "it is put onto the battlefield once");
    // What it could attack: player 1 alone, nobody else and nothing they control that can be attacked.
    assert_eq!(attacking[0].target, Target::Player(THEM));
    assert_eq!(attacking[0].defending, THEM);
}

/// CR 508.4e: what the instruction says each attacks still applies, though the replacement has them enter attacking as well,
/// and nothing is asked - with a player and a planeswalker to choose among, and two creatures put there at once.
#[test]
fn an_instruction_that_names_a_defender_still_applies_to_what_a_replacement_has_arrive_attacking() {
    let (mut game, table, first) = game(&FOOTMAN);
    let second = put(&mut game, table, &FOOTMAN, Zone::hand(YOU), YOU);
    let walker = put(&mut game, table, &WALKER, Zone::BATTLEFIELD, THEM);
    let each = [(first, Target::Object(walker)), (second, Target::Player(THEM))];
    let made = ops::put_all_onto_battlefield_attacking(&mut cx(&mut game), &each, YOU, &[]).expect("nothing is asked");
    let attacked: Vec<(ObjectId, Target, PlayerId)> =
        game.state.attackers.iter().filter(|a| made.contains(&a.id)).map(|a| (a.id, a.target, a.defending)).collect();
    assert_eq!(attacked, vec![(made[0], Target::Object(walker), THEM), (made[1], Target::Player(THEM), THEM)]);
}

/// CR 508.4a, 508.4e: what the instruction says it attacks can't be attacked any more, so it is never an attacking creature,
/// though the replacement has it enter attacking and there is something else to attack.
#[test]
fn a_named_defender_that_is_gone_leaves_the_arriving_creature_out_of_the_combat() {
    let (mut game, table, hand) = game(&FOOTMAN);
    let walker = put(&mut game, table, &WALKER, Zone::graveyard(THEM), THEM);
    let made = ops::put_onto_battlefield_attacking(&mut cx(&mut game), hand, YOU, Target::Object(walker), &[]).expect("nothing is asked");
    assert!(game.state.obj(made).tapped);
    assert!(!game.state.attackers.iter().any(|a| a.id == made));
}

#[test]
fn an_arriving_attackers_defender_is_remembered_after_removal_from_combat() {
    let (mut game, _, hand) = game(&FOOTMAN);
    let made = ops::put_onto_battlefield_with(&mut cx(&mut game), &[(hand, YOU, false)], ZoneReason::Other, &[]).unwrap()[0];
    assert_eq!(game.defending_player(made), Some(THEM));
    ops::remove_from_combat(&mut cx(&mut game), &[made]);
    assert_eq!(game.defending_player(made), Some(THEM), "a resolving unblocked ability still knows its defender");
    assert!(!game.history().all().iter().any(|r| matches!(r.event, Event::Attacks { attacker, .. } if attacker == made)),
        "entering attacking must not generate an attack declaration or its triggers");
}

#[test]
fn a_removed_planeswalker_does_not_erase_an_arriving_attackers_defending_player() {
    let (mut game, table, hand) = game(&FOOTMAN);
    let walker = put(&mut game, table, &WALKER, Zone::BATTLEFIELD, THEM);
    let made = ops::put_onto_battlefield_attacking(&mut cx(&mut game), hand, YOU, Target::Object(walker), &[]).unwrap();
    ops::remove_from_combat(&mut cx(&mut game), &[walker]);
    assert_eq!(game.state.attackers.iter().find(|a| a.id == made).unwrap().target, Target::None);
    assert_eq!(game.defending_player(made), Some(THEM));
    ops::remove_from_combat(&mut cx(&mut game), &[made]);
    assert_eq!(game.defending_player(made), Some(THEM));
}

#[test]
fn a_reselected_defender_is_remembered_after_the_attacker_leaves_combat() {
    let other = PlayerId(2);
    let (mut game, _, hand) = game_with_seats(&FOOTMAN, 3);
    let made = ops::put_onto_battlefield_attacking(&mut cx(&mut game), hand, YOU, Target::Player(THEM), &[]).unwrap();
    ops::set_attack_target(&mut cx(&mut game), made, Target::Player(other));
    assert_eq!(game.defending_player(made), Some(other));
    ops::remove_from_combat(&mut cx(&mut game), &[made]);
    assert_eq!(game.defending_player(made), Some(other), "use its latest actual defender in multiplayer");
    assert!(!game.history().all().iter().any(|r| matches!(r.event, Event::Attacks { attacker, .. } if attacker == made)));
}


#[test]
fn a_departed_arriving_attacker_retains_its_defender_but_the_new_object_does_not() {
    let (mut game, _, hand) = game(&FOOTMAN);
    let made = ops::put_onto_battlefield_attacking(&mut cx(&mut game), hand, YOU, Target::Player(THEM), &[]).unwrap();
    let exiled = cantrip_api::Game::exile(&mut cx(&mut game), made);
    assert_ne!(made, exiled);
    assert_eq!(game.defending_player(made), Some(THEM), "the original incarnation retains the combat relationship");
    assert_eq!(game.defending_player(exiled), None, "a new zone incarnation has never attacked");
}

static HALF: CardDef = CardDef { name: "Attacking Entry Test Half", meld: Some(Meld { with: "Attacking Entry Test Other Half", into: &WHOLE }), ..FOOTMAN };
static OTHER_HALF: CardDef = CardDef { name: "Attacking Entry Test Other Half", meld: Some(Meld { with: "Attacking Entry Test Half", into: &WHOLE }), ..FOOTMAN };
static WHOLE: CardDef = CardDef { name: "Attacking Entry Test Whole", power: Some(9), toughness: Some(9), ..FOOTMAN };

/// The two halves in exile in player 0's declare attackers step.
fn halves() -> (Game, ObjectId, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FOOTMAN, &HALF, &OTHER_HALF])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(); 2], ..Default::default() });
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::DeclareAttackers);
        t.attacked = true;
    });
    let first = put(&mut game, table, &HALF, Zone::exile(YOU), YOU);
    let second = put(&mut game, table, &OTHER_HALF, Zone::exile(YOU), YOU);
    (game, first, second)
}

/// CR 701.42a, 508.4: "meld them into [this]. It enters tapped and attacking": one permanent, attacking what was chosen, and
/// never declared as an attacker.
#[test]
fn a_permanent_melded_attacking_enters_tapped_and_attacking_undeclared() {
    let (mut game, first, second) = halves();
    let whole = ops::meld_attacking(&mut cx(&mut game), first, second, YOU, Target::Player(THEM)).unwrap().expect("they meld");
    assert_eq!(game.chars(whole).name, "Attacking Entry Test Whole");
    assert!(game.state.obj(whole).tapped);
    let attacked: Vec<(ObjectId, Target)> = game.state.attackers.iter().map(|a| (a.id, a.target)).collect();
    assert_eq!(attacked, vec![(whole, Target::Player(THEM))]);
    assert!(!game.history().all().iter().any(|r| matches!(r.event, Event::Attacks { .. })), "no attack was declared");
}

/// CR 508.4: with nothing it can attack it is only tapped, and a meld that says nothing of attacking is neither.
#[test]
fn a_permanent_melded_with_nothing_to_attack_is_tapped_and_a_plain_meld_is_untapped() {
    let (mut game, first, second) = halves();
    let whole = ops::meld_attacking(&mut cx(&mut game), first, second, YOU, Target::None).unwrap().expect("they meld");
    assert!(game.state.obj(whole).tapped && game.state.attackers.is_empty());
    let (mut game, first, second) = halves();
    let whole = ops::meld(&mut cx(&mut game), first, second, YOU).unwrap().expect("they meld");
    assert!(!game.state.obj(whole).tapped && game.state.attackers.is_empty());
}

/// CR 508.4, 110.5b: "put it onto the battlefield attacking" says nothing of tapped, so it enters untapped, attacking what the
/// instruction names and never declared as an attacker; with nothing to attack it only enters. Senu, Keen-Eyed Protector.
#[test]
fn a_creature_put_there_attacking_and_not_tapped_enters_untapped() {
    for (defender, attacked) in [(Target::Player(THEM), vec![Target::Player(THEM)]), (Target::None, Vec::new())] {
        let (mut game, _, hand) = game(&FOOTMAN);
        // Without the Firebrand, whose replacement taps what arrives.
        let firebrand = game.state.battlefield()[0];
        cantrip_api::Game::exile(&mut cx(&mut game), firebrand);
        let made = ops::put_onto_battlefield_untapped_and_attacking(&mut cx(&mut game), hand, YOU, defender).expect("nothing is asked");
        assert!(game.state.obj(made).zone.is(ZoneKind::Battlefield) && !game.state.obj(made).tapped);
        let attacks: Vec<Target> = game.state.attackers.iter().filter(|a| a.id == made).map(|a| a.target).collect();
        assert_eq!(attacks, attacked);
        assert!(!game.history().all().iter().any(|r| matches!(r.event, Event::Attacks { attacker, .. } if attacker == made)));
    }
}
