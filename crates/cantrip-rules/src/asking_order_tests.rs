//! What happens to several players' things at one time is asked about the active player's first, then each other player's in
//! turn order (CR 101.4, 616.1), whatever order the event lists them in, and what is one player's in the order listed
//! (`replace::in_turn_order`). Three players, the second of them active: the turn order is the second, the third, the first.

use super::*;
use crate::Game as RulesGame;
use cantrip_state::{Frame, FrameKind, Request};

const FIRST: PlayerId = PlayerId(0);
const ACTIVE: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);
const IN_TURN: [PlayerId; 3] = [ACTIVE, THIRD, FIRST];

fn damage(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Damage(_))
}
fn twice_the_damage(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.amount *= 2;
    }
}
fn one_more_damage(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.amount += 1;
    }
}
fn mills(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Mill(_))
}
fn mills_twice(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Mill(m) = p {
        m.count *= 2;
    }
}
fn mills_one_more(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Mill(m) = p {
        m.count += 1;
    }
}
fn scries(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Scry(_))
}
fn scries_twice_as_many(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Scry(s) = p {
        s.count *= 2;
    }
}
fn scries_one_more(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Scry(s) = p {
        s.count += 1;
    }
}
fn loses_loyalty(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::LoyaltyLoss(_))
}
fn loses_half(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::LoyaltyLoss(l) = p {
        l.amount /= 2;
    }
}
fn loses_one_less(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::LoyaltyLoss(l) = p {
        l.amount -= 1;
    }
}
fn would_learn_yourself(_: &dyn Query, asker: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Learn(l) if l.player == asker.controller)
}
fn learns_nothing(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Learn(l) = p {
        l.replaced = true;
    }
}
fn would_be_binned(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Graveyard))
}
fn exiled(q: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::ZoneChange(z) = p {
        z.to = Zone::exile(q.obj(z.object).owner);
    }
}
fn to_hand(q: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::ZoneChange(z) = p {
        z.to = Zone::hand(q.obj(z.object).owner);
    }
}
fn damage_to_a_creature(_: &dyn Query, _: &Asker, _: ObjectId, p: &Proposal) -> bool {
    matches!(p, Proposal::Damage(d) if d.target.object().is_some())
}
fn damage_to_the_third(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Damage(d) if d.target == Target::Player(THIRD))
}
fn to_the_active(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.target = Target::Player(ACTIVE);
    }
}
fn no_damage(_: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.amount = 0;
    }
}
fn all_damage(_: &dyn Query, _: &Asker, _: ObjectId, _: &DamageEvent) -> bool {
    true
}
fn chooses_a_color(g: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    g.ask(entering.controller, RequestKind::May { source: entering.object, purpose: Purpose::Ask(&MAY) })?;
    Ok(())
}

fn names_a_color(g: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    g.ask(entering.controller, RequestKind::ChooseColors { source: entering.object, choices: ColorSet::of(Color::Blue).with(Color::Red), count: 1, purpose: ColorUse::Any })?;
    Ok(())
}
fn names_a_type(g: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    g.ask(entering.controller, RequestKind::ChooseSubtype { source: entering.object, choices: vec![Subtype::Goblin, Subtype::Elf], purpose: WordUse::Chosen })?;
    Ok(())
}
fn names_a_card(g: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    g.ask(entering.controller, RequestKind::ChooseName { source: entering.object, looked_at: Vec::new(), suggestion: None, kind: NameKind::ANY })?;
    Ok(())
}

static MAY: Question = Question::new("Asking order", "do it?", "", "Do it", "Don't");

static CREATURE: CardDef =
    CardDef { name: "Asking order creature", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(9), ..CardDef::BLANK };
/// Two effects over every player's damage, mills and graveyard-bound cards, whose order can matter.
static ONE: CardDef = CardDef {
    name: "Asking order one",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[
        replacement(ReplacementKind::Damage, damage, twice_the_damage, "twice the damage"),
        replacement(ReplacementKind::Mill, mills, mills_twice, "twice as many"),
        replacement(ReplacementKind::Scry, scries, scries_twice_as_many, "scry twice as many"),
        replacement(ReplacementKind::LoyaltyLoss, loses_loyalty, loses_half, "half of them"),
        replacement(ReplacementKind::ZoneChange, would_be_binned, exiled, "exiled"),
    ],
    ..CardDef::BLANK
};
static OTHER: CardDef = CardDef {
    name: "Asking order other",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[
        replacement(ReplacementKind::Damage, damage, one_more_damage, "one more damage"),
        replacement(ReplacementKind::Mill, mills, mills_one_more, "one more"),
        replacement(ReplacementKind::Scry, scries, scries_one_more, "scry one more"),
        replacement(ReplacementKind::LoyaltyLoss, loses_loyalty, loses_one_less, "one less"),
        replacement(ReplacementKind::ZoneChange, would_be_binned, to_hand, "to hand"),
    ],
    ..CardDef::BLANK
};
/// A card whose owner may do nothing instead of learning while it is in their graveyard.
static UNLEARNED: CardDef = CardDef {
    name: "Asking order unlearned",
    types: TypeSet::of(&[CardType::Creature]),
    replacements: &[replacement(ReplacementKind::Learn, would_learn_yourself, learns_nothing, "nothing instead of learning").optional(&MAY).in_graveyard()],
    ..CardDef::BLANK
};
/// Moves what would be dealt to THIRD to the active player.
static AWAY: CardDef = CardDef {
    name: "Asking order away",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Damage, damage_to_the_third, to_the_active, "to the active player")],
    ..CardDef::BLANK
};
static LASTING: CardDef = CardDef {
    name: "Asking order lasting",
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, damage_to_a_creature, no_damage, "no damage").optional(&MAY), granted_replacement(ReplacementKind::Damage, damage_to_a_creature, no_damage, "no damage")],
    granted_preventions: &[GrantedPreventionDef { hint: "prevent the next damage", damage: "damage", of_it: None, applies: all_damage, portion: None, then: None, gain_prevented: false, text: "" }],
    ..CardDef::BLANK
};
/// What it enters as is chosen in the second step of an entry, and in the first (CR 616.1e, 616.1c).
static SECOND_STEP: CardDef = CardDef { name: "Asking order second step", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), enters: Some(chooses_a_color), ..CardDef::BLANK };
static FIRST_STEP: CardDef = CardDef { name: "Asking order first step", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), enters_as_copy: Some(chooses_a_color), ..CardDef::BLANK };

static COLOR: CardDef = CardDef { name: "Asking order color", enters: Some(names_a_color), ..SECOND_STEP };
static TYPE: CardDef = CardDef { name: "Asking order type", enters_as_copy: Some(names_a_type), ..FIRST_STEP };
static NAME: CardDef = CardDef { name: "Asking order name", enters: Some(names_a_card), ..SECOND_STEP };
static LEGEND: CardDef = CardDef { name: "Asking order legend", supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false }, ..CREATURE };

fn game(effects: &[&'static CardDef]) -> RulesGame {
    let cards = Box::leak(Box::new(CardTable::new([&CREATURE, &ONE, &OTHER, &LASTING, &SECOND_STEP, &FIRST_STEP, &COLOR, &TYPE, &NAME, &LEGEND, &AWAY, &UNLEARNED])));
    let deck = vec![cards.id_of(&CREATURE); 20];
    let mut game = RulesGame::new(cards, &crate::Setup { decks: vec![deck; 3], ..Default::default() });
    game.state.update_turn(|t| {
        t.number = 1;
        t.active = ACTIVE;
    });
    game.state.frame_push(Frame::new(FrameKind::Settle));
    for &def in effects {
        put(&mut game, def, FIRST, Zone::BATTLEFIELD);
    }
    game
}

fn put(game: &mut RulesGame, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), owner, zone));
    game.state.zone_push(zone, id);
    id
}

/// Every question of `event`, each answered with the first thing it offers.
fn questions(game: &RulesGame, event: impl Fn(&mut Cx)) -> Vec<Request> {
    questions_knowing(game, event).0
}

/// What a player chose, as every player is told it (`Event::Chose`): who, about what, and what.
type Told = (PlayerId, ObjectId, ChoiceMade);

/// `questions`, with the choices every player has been told as each is asked, and once the event is done.
fn questions_knowing(game: &RulesGame, event: impl Fn(&mut Cx)) -> (Vec<Request>, Vec<Vec<Told>>) {
    let mut asked: Vec<Request> = Vec::new();
    let mut knowing = Vec::new();
    loop {
        let mut run = game.clone();
        let frame = run.state.agenda.len() - 1;
        let answers = asked.iter().map(|r| {
            let answer = match &r.kind {
                RequestKind::ChooseReplacement { .. } => Answer::Index(0),
                RequestKind::ChooseCards { cards, .. } => Answer::Cards(vec![cards[0]]),
                RequestKind::May { .. } => Answer::Yes,
                RequestKind::ChooseColors { .. } => Answer::Colors(vec![Color::Blue]),
                RequestKind::ChooseSubtype { choices, .. } => Answer::Subtype(choices[0]),
                RequestKind::ChooseName { .. } => Answer::Name(Some(game.cards.id_of(&CREATURE))),
                other => panic!("{other:?}"),
            };
            (Some(r.player), answer)
        }).collect();
        run.state.update_frame(frame, |f| f.answers = answers);
        event(&mut Cx { g: &mut run, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None });
        knowing.push(run.log.iter().filter_map(|r| match r.event {
            Event::Chose { player, source, choice, .. } => Some((player, source, choice)),
            _ => None,
        }).collect());
        match run.pending() {
            Some(request) => asked.push(request.clone()),
            None => return (asked, knowing),
        }
        assert!(asked.len() < 20, "{asked:?}");
    }
}

fn players(asked: &[Request]) -> Vec<PlayerId> {
    asked.iter().map(|r| r.player).collect()
}

/// A creature of each player, in seat order, which is not turn order.
fn creatures(game: &mut RulesGame) -> Vec<ObjectId> {
    [FIRST, ACTIVE, THIRD].map(|p| put(game, &CREATURE, p, Zone::BATTLEFIELD)).to_vec()
}

#[test]
fn the_order_is_nothing_where_there_is_none_to_make_and_keeps_a_players_own() {
    let mut game = game(&[]);
    let cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let order = |players: &[PlayerId]| replace::in_turn_order(&cx, players.iter().copied());
    assert_eq!(order(&[FIRST, FIRST, FIRST]), None);
    assert_eq!(order(&[ACTIVE, ACTIVE, THIRD, FIRST]), None);
    assert_eq!(order(&[FIRST, THIRD, ACTIVE, THIRD, ACTIVE]), Some(vec![2, 4, 1, 3, 0]));
}

#[test]
fn damage_to_players_and_their_permanents_is_ordered_in_turn_order() {
    let mut game = game(&[&ONE, &OTHER]);
    let source = put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD);
    let theirs = creatures(&mut game);
    let mut hits = vec![(source, Target::Player(FIRST), 1)];
    hits.extend(theirs.iter().map(|&id| (source, Target::Object(id), 1)));
    hits.push((source, Target::Player(ACTIVE), 1));
    let asked = questions(&game, |cx| { damage_together(cx, &hits); });
    assert_eq!(players(&asked), [ACTIVE, ACTIVE, THIRD, FIRST, FIRST]);
    // The active player's own stay in the order listed: the creature, then the player.
    let about: Vec<Target> = asked.iter().map(|r| match &r.kind {
        RequestKind::ChooseReplacement { damage: Some(d), .. } => d.to,
        other => panic!("{other:?}"),
    }).collect();
    assert_eq!(about[..2], [Target::Object(theirs[1]), Target::Player(ACTIVE)]);
}

/// The active player's "you may" about another player's creature comes before the third player's about their own.
#[test]
fn who_may_take_an_effect_on_damage_is_asked_in_their_own_turn() {
    let mut game = game(&[]);
    let (first, third) = (put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD), put(&mut game, &CREATURE, THIRD, Zone::BATTLEFIELD));
    let card = game.cards.id_of(&LASTING);
    for (timestamp, controller) in [(1, THIRD), (2, ACTIVE)] {
        game.state.effect_push(ContinuousEffect {
            source: first, affected: first, controller, timestamp, duration: Duration::EndOfTurn, words: Words::NONE,
            kind: EffectKind::Replacement { card, index: 0, value: 0, into: Target::None, to: Target::Object(if controller == ACTIVE { first } else { third }) },
        });
    }
    // The third player's creature comes first in turn order, its effect the third player's; the first player's, the active's.
    let asked = questions(&game, |cx| { damage_together(cx, &[(first, Target::Object(first), 1), (first, Target::Object(third), 1)]); });
    assert_eq!(players(&asked), [ACTIVE, THIRD]);
}

/// Which damage a shield prevents first (CR 615.7) is one of the choices a player makes in their turn, after the active
/// player has ordered the effects on their own damage.
#[test]
fn a_shields_sources_are_chosen_after_an_earlier_players_replacements() {
    let mut game = game(&[&ONE, &OTHER]);
    let sources = [0; 2].map(|_| put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD));
    let card = game.cards.id_of(&LASTING);
    game.state.effect_push(ContinuousEffect {
        source: sources[0], affected: sources[0], controller: FIRST, timestamp: 1, duration: Duration::EndOfTurn, words: Words::NONE,
        kind: EffectKind::Prevention { card, index: 0, to: Target::Player(FIRST), shield: Shield::Next(1) },
    });
    let hits = [(sources[0], Target::Player(FIRST), 3), (sources[1], Target::Player(FIRST), 3), (sources[0], Target::Player(ACTIVE), 3)];
    let asked = questions(&game, |cx| { damage_together(cx, &hits); });
    assert_eq!(asked[0].player, ACTIVE);
    assert!(matches!(asked[1], Request { player: FIRST, kind: RequestKind::ChooseCards { .. }, .. }), "{asked:?}");
    assert!(asked[1..].iter().all(|r| r.player == FIRST));
    assert_eq!(asked.iter().filter(|r| matches!(r.kind, RequestKind::ChooseCards { .. })).count(), 1, "asked once");
}

/// An effect that asks nobody, on other damage dealt what is a player's, brings no choice of their shields' ahead of their turn.
#[test]
fn a_shields_sources_wait_for_an_earlier_players_choice_whatever_else_applies_to_its_players_damage() {
    let mut game = game(&[]);
    let sources = [0; 2].map(|_| put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD));
    let (theirs, actives) = (put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD), put(&mut game, &CREATURE, ACTIVE, Zone::BATTLEFIELD));
    let card = game.cards.id_of(&LASTING);
    let effects = [
        (FIRST, EffectKind::Prevention { card, index: 0, to: Target::Player(FIRST), shield: Shield::Next(1) }),
        (FIRST, EffectKind::Replacement { card, index: 1, value: 0, into: Target::None, to: Target::Object(theirs) }),
        (ACTIVE, EffectKind::Replacement { card, index: 0, value: 0, into: Target::None, to: Target::Object(actives) }),
    ];
    for (timestamp, (controller, kind)) in (1..).zip(effects) {
        game.state.effect_push(ContinuousEffect { source: sources[0], affected: sources[0], controller, timestamp, duration: Duration::EndOfTurn, words: Words::NONE, kind });
    }
    let hits = [
        (sources[0], Target::Object(theirs), 3),
        (sources[0], Target::Player(FIRST), 3),
        (sources[1], Target::Player(FIRST), 3),
        (sources[0], Target::Object(actives), 3),
    ];
    let asked = questions(&game, |cx| { damage_together(cx, &hits); });
    assert!(matches!(asked[..], [Request { player: ACTIVE, kind: RequestKind::May { .. }, .. }, Request { player: FIRST, kind: RequestKind::ChooseCards { .. }, .. }]), "{asked:?}");
}

#[test]
fn permanents_leaving_together_are_ordered_in_turn_order_and_move_as_listed() {
    let mut game = game(&[&ONE, &OTHER]);
    let theirs = creatures(&mut game);
    let moves: Vec<Moving> = theirs.iter().map(|&id| Moving::to(id, Zone::graveyard(game.state.obj(id).owner))).collect();
    assert_eq!(players(&questions(&game, |cx| { move_together(cx, &moves, ZoneReason::Destroy); })), IN_TURN);
    let frame = game.state.agenda.len() - 1;
    let new = move_together(&mut Cx { g: &mut game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }, &moves, ZoneReason::Destroy);
    assert_eq!(new.iter().map(|&id| game.state.obj(id).owner).collect::<Vec<_>>(), [FIRST, ACTIVE, THIRD]);
}

#[test]
fn players_milling_together_order_their_effects_in_turn_order() {
    let game = game(&[&ONE, &OTHER]);
    let asked = questions(&game, |cx| { mill_together(cx, &[(FIRST, 1), (THIRD, 0), (ACTIVE, 1)]); });
    let counts = asked.iter().take_while(|r| matches!(r.kind, RequestKind::ChooseReplacement { subject: None, .. })).count();
    let (counts, cards) = asked.split_at(counts);
    assert_eq!(players(counts), IN_TURN);
    assert!(players(cards).is_sorted_by_key(|p| IN_TURN.iter().position(|q| q == p)), "{cards:?}");
}

/// `count` of `event` once every question of it is answered with the first thing offered, the player each was asked of, and whether
/// the first effect offered was `ONE`'s.
fn number(game: &RulesGame, event: impl Fn(&mut Cx) -> u32) -> (u32, Vec<PlayerId>, bool) {
    let result = std::cell::Cell::new(0);
    let asked = questions(game, |cx| result.set(event(cx)));
    let one = asked.first().is_some_and(|r| match &r.kind {
        RequestKind::ChooseReplacement { sources, .. } => game.state.obj(sources[0]).card == game.cards.id_of(&ONE),
        other => panic!("{other:?}"),
    });
    (result.get(), players(&asked), one)
}

/// CR 616.1, 614.5: the player who would scry orders the effects on the number, and each applies once.
#[test]
fn the_scrying_player_orders_the_effects_on_how_many_cards() {
    let both = game(&[&ONE, &OTHER]);
    let (count, asked, one) = number(&both, |cx| replace::scry_count(cx, ACTIVE, 2));
    assert_eq!((count, asked), (if one { 5 } else { 6 }, vec![ACTIVE]));
    assert_eq!(number(&game(&[&OTHER, &OTHER]), |cx| replace::scry_count(cx, THIRD, 2)).0, 4);
    assert_eq!(number(&game(&[]), |cx| replace::scry_count(cx, THIRD, 2)), (2, vec![], false));
}

/// CR 616.1: the planeswalker's controller, not its owner, orders the effects on the loyalty counters damage removes; damage that
/// removes none asks nothing.
#[test]
fn a_planeswalkers_controller_orders_the_effects_on_the_loyalty_it_loses() {
    let mut game = game(&[&ONE, &OTHER]);
    let walker = put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD);
    game.state.update_obj(walker, |o| o.controller = THIRD);
    let (lost, asked, one) = number(&game, |cx| replace::loyalty_loss(cx, walker, 5));
    assert_eq!((lost, asked), (if one { 1 } else { 2 }, vec![THIRD]));
    assert_eq!(number(&game, |cx| replace::loyalty_loss(cx, walker, 0)), (0, vec![], false));
}

/// CR 113.6, 614.6: a card in a graveyard replaces its owner's learning alone, if they choose so, and one on the battlefield nobody's.
#[test]
fn a_card_in_a_graveyard_may_replace_its_owners_learning() {
    let learned = |zone: Zone, player: PlayerId| {
        let mut game = game(&[]);
        put(&mut game, &UNLEARNED, ACTIVE, zone);
        let replaced = std::cell::Cell::new(false);
        let asked = questions(&game, |cx| replaced.set(replace::would_learn(cx, player)));
        (replaced.get(), players(&asked))
    };
    assert_eq!(learned(Zone::graveyard(ACTIVE), ACTIVE), (true, vec![ACTIVE]));
    assert_eq!(learned(Zone::graveyard(ACTIVE), THIRD), (false, vec![]));
    assert_eq!(learned(Zone::BATTLEFIELD, ACTIVE), (false, vec![]));
}

/// A player makes every choice of how theirs enters before the next: the active player's is of the second step, the other
/// players' of the first.
#[test]
fn how_permanents_enter_together_is_chosen_in_turn_order() {
    let mut game = game(&[]);
    let objects = [(&FIRST_STEP, FIRST), (&SECOND_STEP, ACTIVE), (&FIRST_STEP, THIRD)]
        .map(|(def, p)| (put(&mut game, def, p, Zone::hand(p)), p, false));
    let asked = questions(&game, |cx| { let _ = put_onto_battlefield(cx, &objects, ZoneReason::Other); });
    assert_eq!(players(&asked), IN_TURN);
    let host = put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD);
    let attached = objects.map(|(id, p, _)| (id, p, host));
    let asked = questions(&game, |cx| { let _ = put_all_onto_battlefield_attached(cx, &attached); });
    assert_eq!(players(&asked), IN_TURN);
}

#[test]
fn how_tokens_enter_together_is_chosen_in_turn_order_and_they_arrive_as_asked_for() {
    let game = game(&[]);
    let tokens = [(&FIRST_STEP, FIRST), (&SECOND_STEP, THIRD), (&SECOND_STEP, ACTIVE)].map(|(def, p)| (game.cards.id_of(def), p));
    let made = std::cell::RefCell::new(Vec::new());
    let asked = questions(&game, |cx| {
        if let Ok(ids) = cantrip_api::Game::create_tokens_together(cx, &tokens) {
            *made.borrow_mut() = ids.iter().map(|&id| cx.s().obj(id).controller).collect();
        }
    });
    assert_eq!(players(&asked), IN_TURN);
    assert_eq!(*made.borrow(), [FIRST, THIRD, ACTIVE]);
}

/// A commander another player controls goes to its owner's command zone if its owner says so (CR 903.9b), in the owner's turn.
#[test]
fn a_commanders_owner_is_asked_in_their_own_turn() {
    let mut game = game(&[]);
    game.state.commander = true;
    let theirs = creatures(&mut game);
    for (&id, controller) in theirs.iter().zip([FIRST, FIRST, ACTIVE]) {
        game.state.update_obj(id, |o| {
            o.commander = true;
            o.commander_id = Some(id);
            o.controller = controller;
        });
    }
    let moves: Vec<Moving> = theirs.iter().map(|&id| Moving::to(id, Zone::hand(game.state.obj(id).owner))).collect();
    let asked = questions(&game, |cx| { move_together(cx, &moves, ZoneReason::Other); });
    assert_eq!(players(&asked), IN_TURN);
}

/// Each player asked how theirs enters knows what the players before them chose for theirs (CR 101.4b), while all of it is
/// still in their hands; the last player's choice is told to nobody, no one choosing after it.
#[test]
fn how_an_earlier_players_permanent_enters_is_known_to_the_players_asked_after_them() {
    let mut game = game(&[]);
    let objects = [(&NAME, FIRST), (&COLOR, ACTIVE), (&TYPE, THIRD)].map(|(def, p)| (put(&mut game, def, p, Zone::hand(p)), p, false));
    let color = (ACTIVE, objects[1].0, ChoiceMade::Color(Color::Blue));
    let subtype = (THIRD, objects[2].0, ChoiceMade::Subtype(Subtype::Goblin));
    let (asked, knowing) = questions_knowing(&game, |cx| { let _ = put_onto_battlefield(cx, &objects, ZoneReason::Other); });
    assert_eq!(players(&asked), IN_TURN);
    assert_eq!(knowing, [vec![], vec![color], vec![color, subtype], vec![color, subtype]]);
    // Tokens made together are asked about the same way: a card name, told to the next player.
    let tokens = [(&TYPE, FIRST), (&NAME, ACTIVE)].map(|(def, p)| (game.cards.id_of(def), p));
    let (_, knowing) = questions_knowing(&game, |cx| { let _ = cantrip_api::Game::create_tokens_together(cx, &tokens); });
    let named = ChoiceMade::Name(game.cards.id_of(&CREATURE));
    assert!(matches!(knowing[1][..], [(ACTIVE, _, name)] if name == named), "{knowing:?}");
}

/// Whether a permanent does what it "may" as it enters is known too, though its card is still in a hand (CR 101.4a hides the
/// card, not what is chosen for it).
#[test]
fn a_you_may_of_a_card_entering_from_a_hand_is_known() {
    let mut game = game(&[]);
    let objects = [(&SECOND_STEP, ACTIVE), (&FIRST_STEP, THIRD)].map(|(def, p)| (put(&mut game, def, p, Zone::hand(p)), p, false));
    let (_, knowing) = questions_knowing(&game, |cx| { let _ = put_onto_battlefield(cx, &objects, ZoneReason::Other); });
    assert_eq!(knowing[1], [(ACTIVE, objects[0].0, ChoiceMade::May(true, Target::None))]);
}

/// What one player alone is asked about an event is announced by nothing but what happens.
#[test]
fn what_one_player_alone_chooses_for_an_event_is_not_told() {
    let mut game = game(&[&ONE, &OTHER]);
    let entering = [&COLOR, &TYPE].map(|def| (put(&mut game, def, ACTIVE, Zone::hand(ACTIVE)), ACTIVE, false));
    let dying = put(&mut game, &CREATURE, ACTIVE, Zone::BATTLEFIELD);
    let (asked, knowing) = questions_knowing(&game, |cx| { let _ = put_onto_battlefield(cx, &entering, ZoneReason::Other); });
    assert_eq!(asked.len(), 2);
    assert!(knowing.iter().all(Vec::is_empty), "{knowing:?}");
    let (asked, knowing) = questions_knowing(&game, |cx| { move_together(cx, &[Moving::to(dying, Zone::graveyard(ACTIVE))], ZoneReason::Destroy); });
    assert_eq!(asked.len(), 1);
    assert!(knowing.iter().all(Vec::is_empty), "{knowing:?}");
}

/// Which effect a player applies first (CR 616.1), and to what, is known to the next, of permanents and of mills.
#[test]
fn the_effect_an_earlier_player_applies_first_is_known() {
    let mut game = game(&[&ONE, &OTHER]);
    let one = game.state.battlefield()[0];
    let theirs = creatures(&mut game);
    let first = |told: &Told| match told {
        &(player, about, ChoiceMade::Effect { of, hint, .. }) => (player, about, of, hint),
        other => panic!("{other:?}"),
    };
    let moves: Vec<Moving> = theirs.iter().map(|&id| Moving::to(id, Zone::graveyard(game.state.obj(id).owner))).collect();
    let (asked, knowing) = questions_knowing(&game, |cx| { move_together(cx, &moves, ZoneReason::Destroy); });
    let RequestKind::ChooseReplacement { hints, .. } = &asked[0].kind else { panic!("{asked:?}") };
    assert_eq!(knowing[1].iter().map(first).collect::<Vec<_>>(), [(ACTIVE, theirs[1], one, &*hints[0])]);
    assert_eq!(knowing[2].iter().map(first).map(|t| (t.0, t.1)).collect::<Vec<_>>(), [(ACTIVE, theirs[1]), (THIRD, theirs[2])]);
    let (_, knowing) = questions_knowing(&game, |cx| { mill_together(cx, &[(FIRST, 1), (ACTIVE, 1)]); });
    assert_eq!(knowing[1].iter().map(first).map(|t| (t.0, t.1, t.2)).collect::<Vec<_>>(), [(ACTIVE, ObjectId::NONE, one)]);
}

/// Whether an earlier player takes an effect they may apply, and to whose damage, and which damage their shield prevents
/// first, are known to the next.
#[test]
fn an_optional_effect_and_a_shields_source_are_known() {
    let mut game = game(&[]);
    let sources = [0; 2].map(|_| put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD));
    let hurt = put(&mut game, &CREATURE, THIRD, Zone::BATTLEFIELD);
    let card = game.cards.id_of(&LASTING);
    let effects = [
        (FIRST, EffectKind::Prevention { card, index: 0, to: Target::Player(FIRST), shield: Shield::Next(1) }),
        (THIRD, EffectKind::Prevention { card, index: 0, to: Target::Player(THIRD), shield: Shield::Next(1) }),
        (ACTIVE, EffectKind::Replacement { card, index: 0, value: 0, into: Target::None, to: Target::Object(hurt) }),
    ];
    for (timestamp, (controller, kind)) in (1..).zip(effects) {
        game.state.effect_push(ContinuousEffect { source: sources[1], affected: sources[1], controller, timestamp, duration: Duration::EndOfTurn, words: Words::NONE, kind });
    }
    let mut hits = vec![(sources[0], Target::Object(hurt), 3)];
    hits.extend([FIRST, THIRD].into_iter().flat_map(|p| sources.map(|s| (s, Target::Player(p), 3))));
    let (asked, knowing) = questions_knowing(&game, |cx| { damage_together(cx, &hits); });
    assert_eq!(players(&asked), IN_TURN, "{asked:?}");
    let taken = (ACTIVE, sources[1], ChoiceMade::May(true, Target::Object(hurt)));
    let shielded = (THIRD, sources[1], ChoiceMade::Object(sources[0]));
    assert_eq!(knowing[..3], [vec![], vec![taken], vec![taken, shielded]]);
}

/// The legend rule asks several players as one event too (CR 704.3, 704.5j): which legend the active player keeps is known to
/// the next, before any leaves.
#[test]
fn the_legend_an_earlier_player_keeps_is_known() {
    let mut game = game(&[]);
    let legends = [THIRD, THIRD, ACTIVE, ACTIVE].map(|p| put(&mut game, &LEGEND, p, Zone::BATTLEFIELD));
    let (asked, knowing) = questions_knowing(&game, |cx| { let _ = crate::settle::state_based_actions(cx); });
    assert_eq!(players(&asked), [ACTIVE, THIRD]);
    assert_eq!(knowing[1], [(ACTIVE, legends[2], ChoiceMade::Object(legends[2]))]);
}

/// A choice that leaves an earlier player with one to make has the order begin again (CR 101.4d): the active player, given
/// THIRD's damage, orders their effects on it before FIRST, who was still to choose, and knowing what gave it to them.
#[test]
fn a_choice_that_gives_an_earlier_player_one_restarts_the_order() {
    let mut game = game(&[&AWAY, &ONE, &OTHER]);
    let away = game.state.battlefield()[0];
    let source = put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD);
    let hits = [(source, Target::Player(FIRST), 3), (source, Target::Player(THIRD), 3)];
    let (asked, knowing) = questions_knowing(&game, |cx| { damage_together(cx, &hits); });
    assert_eq!(players(&asked), [THIRD, ACTIVE, FIRST]);
    assert!(matches!(knowing[1][..], [(THIRD, about, ChoiceMade::Effect { of, .. })] if about == source && of == away), "{knowing:?}");
}

/// What was told as a player was asked stays where it was in the history when another concedes at that question (CR 104.3a),
/// where the event is not worked out again from its start: the leaving comes after it, and it is recorded once.
#[test]
fn a_choice_told_before_a_concession_stays_before_it() {
    let game = game(&[&ONE, &OTHER]);
    let mut run = game.clone();
    let frame = run.state.agenda.len() - 1;
    let play = |run: &mut RulesGame| {
        let mut cx = Cx { g: run, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        mill_together(&mut cx, &[(ACTIVE, 1), (THIRD, 1)]);
        cx.asked_at
    };
    run.state.update_frame(frame, |f| f.answers = vec![(Some(ACTIVE), Answer::Index(0))]);
    let mut again = run.clone();
    // As the question is put: the run goes on past it, and is wound back to there (`Game::run`).
    let told = play(&mut run).expect("a question").1;
    assert_eq!(run.pending().expect("a question").player, THIRD);
    let (answers, events) = run.state.agenda[frame].leave_at;
    assert!(matches!(run.log[told - 1].event, Event::Chose { player: ACTIVE, .. }));
    again.state.update_frame(frame, |f| f.conceded.push((answers, events, THIRD)));
    play(&mut again);
    assert!(again.state.player(THIRD).lost);
    assert_eq!(again.log[..told], run.log[..told]);
    assert_eq!(again.log.iter().filter(|r| matches!(r.event, Event::Chose { .. })).count(), 1);
}
