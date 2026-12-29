//! Exile is one zone, which all players share (CR 406.1), and nothing there is cast or played (CR 601.3, 305.1) but by a rule or an
//! effect that says so: a way a permanent gives that names exile (`GrantedWay::from`), as "you may play a card from exile with a
//! discovery counter on it" does, reaches the cards in it whoever owns them, and its `cost` says which. Over test cards.

use crate::actions::priority_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// A land for the decks.
static FILLER: CardDef = CardDef { name: "Exile Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
/// A creature card in exile: castable for {1} from a hand.
static EXILED_CREATURE: CardDef = CardDef {
    name: "Exile Test Creature",
    cost: generic(1),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};
/// A land card in exile.
static EXILED_LAND: CardDef =
    CardDef { name: "Exile Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// "You may play a card from exile with a discovery counter on it": the card's own mana cost for a spell, nothing for a land.
fn discovered(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller || q.obj(card).counters(CounterKind::Discovery) == 0 {
        return None;
    }
    let c = q.chars(card);
    if c.is(CardType::Land) { Some(Cost::NONE) } else { Some(Cost::mana(q.card(c.card).cost)) }
}

/// The way a permanent gives that names exile.
static FROM_EXILE: CardDef = CardDef {
    name: "Exile Test Explorer",
    types: TypeSet::of(&[CardType::Artifact]),
    granted_ways: &[GrantedWay { text: "from exile", cost: discovered, from: ZoneKind::Exile, lands: true, permission: true, ..GrantedWay::CAST }],
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    Box::leak(Box::new(CardTable::new([&FILLER, &EXILED_CREATURE, &EXILED_LAND, &FROM_EXILE])))
}

/// Your precombat main phase, a colorless mana in your pool.
fn game() -> Game {
    let table = table();
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut game = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    let source = game.state.zone(Zone::library(YOU))[0];
    game.state.add_mana(YOU, Mana::C, 1, source, None, ManaLasts::Step, false);
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    game
}

/// A creature and a land card in exile that `owner` owns, with a discovery counter each if `counted`.
fn exiled(game: &mut Game, owner: PlayerId, counted: bool) -> [ObjectId; 2] {
    [&EXILED_CREATURE, &EXILED_LAND].map(|def| {
        let id = game.state.push_obj(Obj::new(game.cards.id_of(def), owner, Zone::exile(owner)));
        game.state.zone_push(Zone::exile(owner), id);
        if counted {
            cantrip_api::Game::add_counters(&mut cx(game), id, CounterKind::Discovery, 1);
        }
        id
    })
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: Some(YOU), producing: None, reached: None }
}

/// The casts and land plays `player` is offered of `card`.
fn offers(game: &mut Game, player: PlayerId, card: ObjectId) -> Vec<ActionKind> {
    let mut cx = cx(game);
    priority_options(&mut cx, player)
        .into_iter()
        .filter(|o| o.source == Some(card) && matches!(o.kind, ActionKind::CastSpell | ActionKind::PlayLand))
        .map(|o| o.kind)
        .collect()
}

/// The way reaches every card it names, yours or an opponent's, for its controller alone, and no card it doesn't name.
#[test]
fn a_way_that_names_exile_reaches_the_cards_it_names_whoever_owns_them() {
    let mut game = game();
    let mine = exiled(&mut game, YOU, true);
    let theirs = exiled(&mut game, THEM, true);
    let plain = [exiled(&mut game, YOU, false), exiled(&mut game, THEM, false)].concat();
    for card in [mine, theirs].concat() {
        assert!(offers(&mut game, YOU, card).is_empty(), "nothing plays a card in exile without a way to it");
    }
    let id = game.state.push_obj(Obj::new(game.cards.id_of(&FROM_EXILE), YOU, Zone::BATTLEFIELD));
    game.state.zone_push(Zone::BATTLEFIELD, id);
    for [creature, land] in [mine, theirs] {
        assert_eq!(offers(&mut game, YOU, creature), vec![ActionKind::CastSpell]);
        assert_eq!(offers(&mut game, YOU, land), vec![ActionKind::PlayLand]);
        assert!(offers(&mut game, THEM, creature).is_empty());
        assert!(offers(&mut game, THEM, land).is_empty());
    }
    for card in plain {
        assert!(offers(&mut game, YOU, card).is_empty(), "a card without the counter");
    }
}
