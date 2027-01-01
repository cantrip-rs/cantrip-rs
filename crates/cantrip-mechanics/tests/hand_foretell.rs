//! Foretell given to the nonland cards in a hand by a rule (`PlayRule::HandForetell`, CR 702.143a, 116.2h): a special action of
//! the player's own, offered for each such card any time they have priority during their turn, for {2}, which exiles the card
//! face down and lets it be cast on a later turn for its mana cost reduced by {2}. The cards here are small probes for the
//! rule, not card implementations.

use std::sync::OnceLock;

use cantrip_api::*;
use cantrip_mechanics::foretell;
use cantrip_rules::{describe, Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind};

const ME: PlayerId = PlayerId(0);
const OPPONENT: PlayerId = PlayerId(1);

static SPELL: CardDef = CardDef {
    name: "Foretell Probe Spell",
    oracle: true,
    cost: ManaCost { generic: 3, symbols: [0, 1, 0, 0, 0, 0], ..ManaCost::ZERO },
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: Some(SpellDef::MODAL),
    ..CardDef::BLANK
};

/// No mana cost at all.
static COSTLESS: CardDef = CardDef { name: "Foretell Probe Costless", cost: ManaCost::ZERO, has_cost: false, ..SPELL };

/// A card with foretell of its own, "Foretell {U}".
static FORETELLER: CardDef = CardDef {
    name: "Foretell Probe Foreteller",
    foretell: Some(ManaCost { symbols: [0, 1, 0, 0, 0, 0], ..ManaCost::ZERO }),
    abilities: &[foretell::ABILITY],
    ..SPELL
};

static LAND: CardDef = CardDef { name: "Foretell Probe Land", oracle: true, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

static SOURCE: CardDef = CardDef {
    name: "Foretell Probe Source",
    oracle: true,
    types: TypeSet::of(&[CardType::Artifact]),
    play_rules: &[PlayRule::HandForetell],
    ..CardDef::BLANK
};

fn plus_foretold_cards(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = foretell::foretold_cards_in_exile(q.state(), q.controller(source)) as i32;
    chars.power = chars.power.map(|v| v + n);
}

/// "This creature gets +1/+0 for each foretold card you own in exile", as Alrund, God of the Cosmos counts them.
static COUNTER: CardDef = CardDef {
    name: "Foretell Probe Counter",
    oracle: true,
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    statics: &[static_ability(Layer::PtModify, cantrip_mechanics::statics::itself, plus_foretold_cards, "This creature gets +1/+0 for each foretold card you own in exile.")],
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| CardTable::new([&SPELL, &COSTLESS, &FORETELLER, &LAND, &SOURCE, &COUNTER]))
}

/// A game in which the first player has priority in `step` of `active`'s turn, holding `card` among lands, with two colorless
/// mana in their pool and a source of the rule for each player in `sources`.
fn game(card: &str, sources: &[PlayerId], active: PlayerId, step: Step) -> (RulesGame, ObjectId) {
    let cards = table();
    let (held, land) = (cards.find(card).unwrap(), cards.find("Foretell Probe Land").unwrap());
    let mut game = RulesGame::new(cards, &Setup { decks: vec![vec![held, land, land, land, land, land, land], vec![land; 7]], seed: 1, ..Setup::default() });
    let id = game.state.zone(Zone::hand(ME)).iter().copied().find(|&id| game.state.obj(id).card == held).unwrap();
    for &player in sources {
        let permanent = game.state.push_obj(Obj::new(cards.find("Foretell Probe Source").unwrap(), player, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, permanent);
    }
    game.state.update_turn(|t| {
        t.number = 1;
        t.active = active;
        t.priority = ME;
        t.set_step(step);
        t.began = true;
    });
    game.state.add_mana(ME, Mana::C, 2, ObjectId::NONE, None, ManaLasts::Step, false);
    game.state.frame_push(Frame::new(FrameKind::Priority));
    game.run();
    (game, id)
}

/// The foretell actions offered: every option of a special action, the player's own or the card's.
fn foretells(game: &RulesGame) -> Vec<ActionOption> {
    match &game.pending().expect("a priority request").kind {
        RequestKind::Priority { options } => {
            options.iter().filter(|o| o.kind == ActionKind::ActivateAbility && describe(game.cards, &game.state, &game.log, o).starts_with("Foretell")).cloned().collect()
        }
        other => panic!("expected priority, got {other:?}"),
    }
}

/// Take the one foretell action offered for `card` and pay it: the card in exile.
fn foretold(card: &str) -> (RulesGame, ObjectId) {
    let (mut game, id) = game(card, &[ME], ME, Step::PrecombatMain);
    let [option] = foretells(&game).try_into().expect("one foretell action");
    assert_eq!(option.source, Some(id), "of the card in hand");
    let request = game.pending().unwrap().clone();
    game.answer(request.id, request.player, Answer::Act(Action::of(&option))).unwrap();
    game.run();
    while let Some(RequestKind::PayCosts { options, .. }) = game.pending().map(|r| r.kind.clone()) {
        let pay = options.iter().find(|o| o.kind == ActionKind::AssignMana).or_else(|| options.iter().find(|o| o.kind == ActionKind::ConfirmCasting)).expect("a way to pay");
        let request = game.pending().unwrap().clone();
        game.answer(request.id, request.player, Answer::Act(Action::of(pay))).unwrap();
        game.run();
    }
    assert_eq!(game.state.player(ME).pool.0[Mana::C as usize], 0, "{{2}} paid");
    let exiled = *game.state.zone(Zone::exile(ME)).first().expect("exiled");
    assert!(game.state.obj(exiled).face_down, "face down");
    (game, exiled)
}

/// What the permission to play `card` from exile says it costs: its own foretell cost, or its mana cost less so much.
fn later_cost(game: &RulesGame, card: ObjectId) -> (Option<ManaCost>, Foretell) {
    let permission = game.state.permissions.iter().find(|p| p.what == Playable::Card(card)).expect("foretold");
    assert!(permission.grant.later_turns, "on a later turn only");
    (permission.grant.instead, permission.grant.foretell)
}

/// Whether `card` may be cast from exile two turns later.
fn castable_later(mut game: RulesGame, card: ObjectId) -> bool {
    game.state.update_turn(|t| t.number += 2);
    game.state.frame_push(Frame::new(FrameKind::Priority));
    game.run();
    match &game.pending().expect("a priority request").kind {
        RequestKind::Priority { options } => options.iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)),
        other => panic!("expected priority, got {other:?}"),
    }
}

/// CR 702.143a, 118.7a: the card is exiled face down for {2}, to be cast later for its mana cost less {2} of its generic mana.
#[test]
fn a_foretold_card_costs_its_mana_cost_less_two_generic() {
    let (game, card) = foretold("Foretell Probe Spell");
    assert_eq!(later_cost(&game, card), (None, Foretell::ManaCostLess(2)));
    assert!(castable_later(game, card));
}

/// CR 118.6: a card with no mana cost may be foretold, and has no foretell cost to be cast for.
#[test]
fn a_card_with_no_mana_cost_is_foretold_and_never_cast_for_it() {
    let (game, card) = foretold("Foretell Probe Costless");
    assert!(!castable_later(game, card));
}

/// "Each nonland card in your hand": the six lands held are offered nothing, whatever else is; two such rules give it once.
#[test]
fn each_nonland_card_has_it_once() {
    assert_eq!(foretells(&game("Foretell Probe Spell", &[ME, ME], ME, Step::PrecombatMain).0).len(), 1);
    assert!(foretells(&game("Foretell Probe Land", &[ME], ME, Step::PrecombatMain).0).is_empty());
}

/// "Without foretell": a card that has foretell keeps its own alone.
#[test]
fn a_card_with_foretell_keeps_its_own() {
    let (game, card) = foretold("Foretell Probe Foreteller");
    let own = ManaCost { symbols: [0, 1, 0, 0, 0, 0], ..ManaCost::ZERO };
    assert_eq!(later_cost(&game, card), (Some(own), Foretell::Printed), "its own foretell cost");
}

/// "In your hand": the rule is for its controller's hand.
#[test]
fn only_the_rules_controller_foretells() {
    assert!(foretells(&game("Foretell Probe Spell", &[], ME, Step::PrecombatMain).0).is_empty(), "no rule");
    assert!(foretells(&game("Foretell Probe Spell", &[OPPONENT], ME, Step::PrecombatMain).0).is_empty(), "the opponent's rule");
}

/// CR 116.2h: any time the player has priority during their own turn, in any step, and never during another player's.
#[test]
fn it_is_taken_any_time_in_ones_own_turn() {
    assert_eq!(foretells(&game("Foretell Probe Spell", &[ME], ME, Step::Upkeep).0).len(), 1);
    assert_eq!(foretells(&game("Foretell Probe Spell", &[ME], ME, Step::BeginCombat).0).len(), 1);
    assert!(foretells(&game("Foretell Probe Spell", &[ME], OPPONENT, Step::PrecombatMain).0).is_empty());
}

/// CR 702.143c-d, 611.3a: a card already in exile counts from the moment it becomes foretold, which writes nothing but the
/// permission, and no longer than it is so; another player's count is their own.
#[test]
fn a_static_ability_counts_a_foretold_card_as_soon_as_it_is_one() {
    let cards = table();
    let (mut game, _) = game("Foretell Probe Spell", &[], ME, Step::PrecombatMain);
    let [mine, theirs] = [ME, OPPONENT].map(|player| {
        let id = game.state.push_obj(Obj::new(cards.find("Foretell Probe Counter").unwrap(), player, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    });
    game.state.see_statics();
    let card = game.state.push_obj(Obj::new(cards.find("Foretell Probe Costless").unwrap(), ME, Zone::exile(ME)));
    game.state.zone_push(Zone::exile(ME), card);
    let powers = |game: &RulesGame| [game.chars(mine).power, game.chars(theirs).power];
    assert_eq!(powers(&game), [Some(0), Some(0)]);
    let grant = PlayGrant { foretell: Foretell::Printed, spells: SpellsAllowed::None, ..PlayGrant::CAST };
    game.state.permission_push(PlayPermission { what: Playable::Card(card), player: ME, grant, by: Grant::new(card, AbilityRef::default()), turn: 0, timestamp: 0 });
    assert_eq!(powers(&game), [Some(1), Some(0)]);
    game.state.permissions_retain(|_| false);
    assert_eq!(powers(&game), [Some(0), Some(0)]);
}
