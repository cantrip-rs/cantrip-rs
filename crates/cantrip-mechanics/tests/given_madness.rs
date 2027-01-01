//! Madness a permanent gives to cards elsewhere (CR 702.35a, Falkenrath Gorger), over test cards: each madness ability the card
//! has is a replacement effect of its own, its owner chooses which applies (CR 616.1), and the triggered ability linked to it
//! (CR 607.5) offers the cast for its cost alone, though what gave it has left since (CR 113.7a).

use cantrip_api::*;
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const fn generic(n: u32) -> ManaCost {
    ManaCost { generic: n, ..ManaCost::ZERO }
}

static FILLER: CardDef = CardDef { name: "Given Madness Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
/// A {2} creature card with no madness of its own.
static BEAR: CardDef = CardDef {
    name: "Given Madness Test Bear",
    types: TypeSet::of(&[CardType::Creature]),
    cost: generic(2),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};
/// The same with madness {1}.
static MAD: CardDef = CardDef { name: "Given Madness Test Mad", madness: Some(generic(1)), text: "Madness {1}", ..BEAR };
/// The same with madness—{1}, Pay 3 life.
static MAD_FOR_LIFE: CardDef = CardDef { name: "Given Madness Test Mad For Life", madness_life: 3, text: "Madness—{1}, Pay 3 life.", ..MAD };
/// A creature card with no mana cost.
static COSTLESS: CardDef = CardDef { name: "Given Madness Test Costless", has_cost: false, cost: ManaCost::ZERO, ..BEAR };

fn creature_card_you_own_elsewhere(q: &dyn Query, me: &Asker, card: ObjectId) -> bool {
    q.obj(card).owner == me.controller && !q.obj(card).zone.is(ZoneKind::Battlefield) && q.chars(card).is(CardType::Creature)
}
fn its_mana_cost(q: &dyn Query, card: CardId) -> Option<ManaCost> {
    let def = q.card(card);
    def.has_cost.then_some(def.cost)
}
/// "Each creature card you own that isn't on the battlefield has madness. The madness cost is equal to its mana cost."
static GIVER: CardDef = CardDef {
    name: "Given Madness Test Giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    granted_madness: &[GrantedMadness { text: "The giver's madness", has: creature_card_you_own_elsewhere, cost: its_mana_cost }],
    ..CardDef::BLANK
};
/// Another card that gives madness, for {3}.
static DEARER: CardDef = CardDef {
    name: "Given Madness Test Dearer Giver",
    granted_madness: &[GrantedMadness {
        text: "The dearer giver's madness",
        has: creature_card_you_own_elsewhere,
        cost: |_, _| Some(generic(3)),
    }],
    ..GIVER
};

/// "Each player discards the first creature card in their hand."
static DISCARD: CardDef = CardDef {
    name: "Given Madness Test Discard",
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[], |g, _| {
        for player in [YOU, THEM] {
            let hand = g.state().zone(Zone::hand(player)).to_vec();
            if let Some(&card) = hand.iter().find(|&&c| g.chars(c).is(CardType::Creature)) {
                g.discard(card);
            }
        }
        Ok(())
    }),
    ..CardDef::BLANK
};

/// "Exile each enchantment."
static BE_GONE: CardDef = CardDef {
    name: "Given Madness Test Be Gone",
    spell: spell(&[], |g, _| {
        for id in g.state().battlefield().to_vec() {
            if g.chars(id).is(CardType::Enchantment) {
                g.exile(id);
            }
        }
        Ok(())
    }),
    ..DISCARD
};

struct Table {
    g: RulesGame,
    cards: &'static CardTable,
    /// The hints of every choice between replacement effects asked so far.
    asked: Vec<Vec<String>>,
}

impl Table {
    /// Your main phase with `board` on the battlefield and {C}{C}{C}{C} in your pool, a discard spell and `card` in `owner`'s
    /// hand.
    fn new(board: &[&'static CardDef], owner: PlayerId, card: &'static CardDef) -> Table {
        let cards: &'static CardTable =
            Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &MAD, &MAD_FOR_LIFE, &COSTLESS, &GIVER, &DEARER, &DISCARD, &BE_GONE])));
        let deck = || vec![cards.id_of(&FILLER); 20];
        let mut g = RulesGame::new(cards, &Setup { decks: vec![deck(), deck()], ..Default::default() });
        g.verify = true;
        while !g.state.agenda.is_empty() {
            g.state.frame_remove(0);
        }
        g.state.update_turn(|t| {
            t.active = YOU;
            t.priority = YOU;
            t.set_step(Step::PrecombatMain);
            t.number = 1;
        });
        g.state.frame_push(Frame::new(FrameKind::Priority));
        g.state.add_mana(YOU, Mana::C, 4, ObjectId::NONE, None, ManaLasts::Step, false);
        let mut table = Table { g, cards, asked: Vec::new() };
        for def in board {
            table.put(def, YOU, Zone::BATTLEFIELD);
        }
        table.put(card, owner, Zone::hand(owner));
        table.put(&DISCARD, YOU, Zone::hand(YOU));
        table.put(&BE_GONE, YOU, Zone::hand(YOU));
        table
    }

    fn put(&mut self, def: &'static CardDef, owner: PlayerId, zone: Zone) {
        let mut obj = Obj::new(self.cards.id_of(def), owner, zone);
        obj.timestamp = self.g.state.timestamp();
        let id = self.g.state.push_obj(obj);
        self.g.state.zone_push(zone, id);
        self.g.state.see_statics();
    }

    fn answer(&mut self, answer: Answer) {
        let r = self.g.pending().cloned().expect("a question");
        self.g.answer(r.id, r.player, answer).expect("a legal answer");
    }

    /// Answers what is asked until a player has priority: the replacement effect whose hint has `madness` in it, yes to the
    /// cast, and the mana in the pool.
    fn settle(&mut self, madness: &str) {
        for _ in 0..40 {
            self.g.run();
            let r = self.g.pending().cloned().expect("a question");
            let answer = match &r.kind {
                RequestKind::Priority { .. } => return,
                RequestKind::ChooseReplacement { hints, .. } => {
                    self.asked.push(hints.iter().map(|h| h.to_string()).collect());
                    Answer::Index(hints.iter().position(|h| h.contains(madness)).expect("that madness is a choice") as _)
                }
                RequestKind::PayCosts { options, .. } => {
                    let confirm = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("the pool pays it");
                    Answer::Act(Action::of(confirm))
                }
                RequestKind::May { .. } => Answer::Yes,
                other => panic!("unexpected question {other:?}"),
            };
            self.answer(answer);
        }
        panic!("never settled");
    }

    /// Casts the discard spell and resolves it: the madness ability, if the card has one, is on the stack.
    fn discard(&mut self, madness: &str) {
        self.g.run();
        self.cast(&DISCARD, madness);
    }

    /// Every permanent that gives madness is exiled by a spell.
    fn givers_leave(&mut self) {
        self.cast(&BE_GONE, "");
        assert_eq!(self.count(Zone::BATTLEFIELD, &GIVER), 0);
    }

    /// Casts `spell` from your hand and passes until it has resolved.
    fn cast(&mut self, spell: &'static CardDef, madness: &str) {
        let r = self.g.pending().cloned().expect("a question");
        let RequestKind::Priority { options } = &r.kind else { panic!("not priority: {:?}", r.kind) };
        let cast = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source.is_some_and(|s| self.is(s, spell)));
        self.answer(Answer::Act(Action::of(cast.expect("the spell is offered"))));
        self.settle(madness);
        self.pass_while(madness, |t| t.g.state.stack.iter().any(|i| t.is(i.object, spell)));
    }

    fn pass_while(&mut self, madness: &str, more: impl Fn(&Table) -> bool) {
        while more(self) {
            self.answer(Answer::Pass);
            self.settle(madness);
        }
    }

    fn resolve_all(&mut self) {
        self.pass_while("", |t| !t.g.state.stack.is_empty());
    }

    fn is(&self, id: ObjectId, def: &'static CardDef) -> bool {
        self.g.state.obj(id).card == self.cards.id_of(def)
    }

    fn count(&self, zone: Zone, def: &'static CardDef) -> usize {
        self.g.state.zone(zone).iter().filter(|&&id| self.is(id, def)).count()
    }

    fn mana(&self) -> u32 {
        self.g.state.player(YOU).pool.total()
    }
}

#[test]
fn a_card_given_madness_is_cast_for_the_given_cost() {
    let mut t = Table::new(&[&GIVER], YOU, &BEAR);
    t.discard("");
    assert!(t.asked.is_empty(), "one madness ability is no choice: {:?}", t.asked);
    assert_eq!(t.count(Zone::exile(YOU), &BEAR), 1);
    t.resolve_all();
    assert_eq!((t.count(Zone::BATTLEFIELD, &BEAR), t.mana()), (1, 2));
}

/// A card with madness given another one: its owner chooses which exiles it, and that one's cost is paid (CR 616.1, 607.5).
#[test]
fn the_owner_chooses_between_its_own_madness_and_a_given_one() {
    for (choice, left) in [("its madness cost", 3), ("The giver's", 2)] {
        let mut t = Table::new(&[&GIVER], YOU, &MAD);
        t.discard(choice);
        assert_eq!(t.asked.len(), 1, "{choice}: {:?}", t.asked);
        assert_eq!(t.asked[0].len(), 2, "{choice}: {:?}", t.asked);
        t.resolve_all();
        assert_eq!((t.count(Zone::BATTLEFIELD, &MAD), t.mana()), (1, left), "{choice}");
    }
}

/// The life a card's own madness cost has is no part of the cost of one it was given (CR 119.4, 607.5).
#[test]
fn the_life_of_its_own_madness_is_not_paid_for_a_given_one() {
    for (choice, left, life) in [("its madness cost", 3, 17), ("The giver's", 2, 20)] {
        let mut t = Table::new(&[&GIVER], YOU, &MAD_FOR_LIFE);
        t.discard(choice);
        t.resolve_all();
        assert_eq!((t.count(Zone::BATTLEFIELD, &MAD_FOR_LIFE), t.mana(), t.g.state.player(YOU).life), (1, left, life), "{choice}");
    }
}

/// A card that has left exile had madness as it did (CR 608.2h), whatever becomes of the giver afterwards.
#[test]
fn a_card_that_left_exile_had_the_madness_it_had_there() {
    for giver_leaves_first in [false, true] {
        let mut t = Table::new(&[&GIVER], YOU, &BEAR);
        t.discard("");
        let exiled = t.g.state.zone(Zone::exile(YOU))[0];
        assert!(t.g.has_madness(exiled));
        if giver_leaves_first {
            t.givers_leave();
            assert!(!t.g.has_madness(exiled));
        }
        t.resolve_all();
        if !giver_leaves_first {
            t.givers_leave();
        }
        assert_eq!(t.count(Zone::BATTLEFIELD, &BEAR), 1);
        assert_eq!(t.g.has_madness(exiled), !giver_leaves_first);
    }
}

/// Two permanents that give the same madness are no choice; two that give different ones are.
#[test]
fn the_same_madness_given_twice_is_no_choice() {
    let mut t = Table::new(&[&GIVER, &GIVER], YOU, &BEAR);
    t.discard("");
    assert!(t.asked.is_empty(), "{:?}", t.asked);
    let mut t = Table::new(&[&GIVER, &DEARER], YOU, &BEAR);
    t.discard("dearer");
    assert_eq!(t.asked, [["The giver's madness", "The dearer giver's madness"]]);
    t.resolve_all();
    assert_eq!((t.count(Zone::BATTLEFIELD, &BEAR), t.mana()), (1, 1));
}

/// The triggered ability is independent of the permanent that gave the madness (CR 113.7a).
#[test]
fn it_is_cast_for_the_given_cost_once_the_giver_has_left() {
    let mut t = Table::new(&[&GIVER], YOU, &MAD);
    t.discard("The giver's");
    t.givers_leave();
    t.resolve_all();
    assert_eq!((t.count(Zone::BATTLEFIELD, &MAD), t.mana()), (1, 2));
}

/// A madness cost equal to a mana cost the card does not have can't be paid (CR 118.6): it is exiled, then put into the
/// graveyard uncast.
#[test]
fn a_card_with_no_mana_cost_is_exiled_and_not_cast() {
    let mut t = Table::new(&[&GIVER], YOU, &COSTLESS);
    t.discard("");
    assert_eq!(t.count(Zone::exile(YOU), &COSTLESS), 1);
    t.resolve_all();
    assert_eq!((t.count(Zone::graveyard(YOU), &COSTLESS), t.mana()), (1, 4));
}

/// "You own": an opponent's card has none, and without the giver no card has.
#[test]
fn only_the_cards_the_giver_names_have_it() {
    for (board, owner) in [(&[&GIVER][..], THEM), (&[][..], YOU)] {
        let mut t = Table::new(board, owner, &BEAR);
        t.discard("");
        assert_eq!(t.count(Zone::graveyard(owner), &BEAR), 1);
        assert!(t.g.state.stack.is_empty());
    }
}
