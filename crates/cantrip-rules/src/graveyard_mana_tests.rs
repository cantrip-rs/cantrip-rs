//! A mana ability activated from the graveyard (CR 113.6, 605.1a, 605.3a: Jack-o'-Lantern's "{1}, Exile this card from your
//! graveyard: Add one mana of any color"), over test cards: whose it is and from where, that it is there with priority and while a
//! cost is paid - its own included - and counts for what a player could pay, and that a card that lost it has none.

use crate::mana::available::{available, available_in_public};
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static PLAIN: CardDef = CardDef {
    name: "Graveyard Mana Test Source", types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(TAP, add(Mana::C), "{T}: Add {C}.")], ..CardDef::BLANK
};
static GREEN: CardDef = CardDef {
    name: "Graveyard Mana Test Green Source", types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")], ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Graveyard Mana Test Filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static LANTERN: CardDef = CardDef {
    name: "Graveyard Mana Test Lantern", types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(cost("{1}").and(EXILE_THIS), add_any_color(1), "{1}, Exile this card from your graveyard: Add one mana of any color.").from(ZoneKind::Graveyard)],
    ..CardDef::BLANK
};
static SPELL: CardDef = CardDef { name: "Graveyard Mana Test Spell", cost: mana("{G}"), has_cost: true, types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
/// "Cards in graveyards lose all abilities."
static JAILER: CardDef = CardDef {
    name: "Graveyard Mana Test Jailer", types: TypeSet::of(&[CardType::Artifact]),
    statics: &[loses_all_abilities(|view, _, affected, _| view.state().obj(affected).zone.is(ZoneKind::Graveyard), "Cards in graveyards lose all abilities.").everywhere()],
    ..CardDef::BLANK
};

fn put(game: &mut Game, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), owner, zone));
    let timestamp = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = timestamp);
    game.state.zone_push(zone, id);
    game.state.see_statics();
    id
}

/// Your first main phase, the {G} spell alone in your hand, `sources` colorless sources and `others` on your battlefield, and the
/// lantern in each of `lanterns`: the game, the sources, the lanterns and the spell.
fn game(sources: usize, others: &[&'static CardDef], lanterns: &[(PlayerId, Zone)], manual: bool) -> (Game, Vec<ObjectId>, Vec<ObjectId>, ObjectId) {
    let cards = Box::leak(Box::new(CardTable::new([&PLAIN, &GREEN, &FILLER, &LANTERN, &SPELL, &JAILER])));
    let setup = Setup {
        decks: vec![vec![cards.id_of(&FILLER); 20]; 2],
        variant: vec![crate::SeatVariant { starting_hand_size: Some(0), ..crate::SeatVariant::default() }],
        manual_mana: if manual { vec![YOU] } else { Vec::new() },
        ..Setup::default()
    };
    let mut game = Game::new(cards, &setup);
    let plain = (0..sources).map(|_| put(&mut game, &PLAIN, YOU, Zone::BATTLEFIELD)).collect();
    for def in others {
        put(&mut game, def, YOU, Zone::BATTLEFIELD);
    }
    let lanterns = lanterns.iter().map(|&(owner, zone)| put(&mut game, &LANTERN, owner, zone)).collect();
    let spell = put(&mut game, &SPELL, YOU, Zone::hand(YOU));
    game.verify = true;
    game.run();
    for _ in 0..40 {
        if game.state.turn.step() == Step::PrecombatMain && game.pending().is_some_and(|r| r.player == YOU) {
            break;
        }
        let request = game.pending().cloned().expect("priority");
        game.answer(request.id, request.player, Answer::Pass).expect("pass");
    }
    (game, plain, lanterns, spell)
}

/// The options of the question asked, and whether it is a payment.
fn asked(game: &Game) -> (Vec<ActionOption>, bool) {
    match &game.pending().expect("a question").kind {
        RequestKind::Priority { options } => (options.clone(), false),
        RequestKind::PayCosts { options, .. } => (options.clone(), true),
        other => panic!("{other:?}"),
    }
}

/// The sources of the abilities offered.
fn abilities(game: &Game) -> Vec<ObjectId> {
    asked(game).0.iter().filter(|o| o.kind == ActionKind::ActivateAbility).filter_map(|o| o.source).collect()
}

fn take(game: &mut Game, kind: ActionKind, source: ObjectId, color: Option<Color>) {
    let request = game.pending().cloned().expect("a question");
    let option = asked(game).0.into_iter().find(|o| o.kind == kind && o.source == Some(source)).expect("offered");
    game.answer(request.id, YOU, Answer::Act(Action { color, ..Action::of(&option) })).expect("taken");
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// CR 605.3a: the {G} owed for the spell can come only from the lantern, whose own {1} is paid by the source; while that is paid the
/// lantern itself is not offered again (CR 605.3c). The other player's lantern is theirs.
#[test]
fn a_lantern_in_your_graveyard_pays_for_a_spell_and_its_own_cost_is_paid_meanwhile() {
    let (mut game, plain, lanterns, spell) = game(1, &[], &[(YOU, Zone::graveyard(YOU)), (THEM, Zone::graveyard(THEM))], false);
    assert_eq!(abilities(&game), [plain[0], lanterns[0]], "with priority");
    let option = asked(&game).0.into_iter().find(|o| o.source == Some(lanterns[0])).expect("offered");
    assert_eq!(option.color_choices, ColorSet(0b11111));
    take(&mut game, ActionKind::CastSpell, spell, None);
    assert_eq!((abilities(&game), asked(&game).1), (vec![plain[0], lanterns[0]], true), "while the spell is paid for");
    take(&mut game, ActionKind::ActivateAbility, lanterns[0], Some(Color::Green));
    assert_eq!((abilities(&game), asked(&game).1), (vec![plain[0]], true), "while its {{1}} is paid");
    take(&mut game, ActionKind::ActivateAbility, plain[0], None);
    assert!(!asked(&game).1, "all paid");
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.player(YOU).pool.total(), 0);
    assert!(game.state.zone(Zone::graveyard(YOU)).is_empty(), "exiled");
    assert_eq!(game.state.zone(Zone::graveyard(THEM)).len(), 1);
}

/// What a player could pay counts it, to anyone, for its own graveyard alone, with mana for its {1}, and for a card that still has the
/// ability (CR 613.1f).
#[test]
fn what_you_could_pay_counts_a_lantern_in_your_graveyard_alone() {
    let (yours, theirs) = ((YOU, Zone::graveyard(YOU)), (THEM, Zone::graveyard(THEM)));
    let cases: [(usize, &[&'static CardDef], &[(PlayerId, Zone)], bool); 7] = [
        (1, &[], &[], false),
        (1, &[], &[yours], true),
        (0, &[], &[yours], false),
        (1, &[], &[theirs], false),
        (1, &[], &[(YOU, Zone::hand(YOU))], false),
        (1, &[], &[(YOU, Zone::BATTLEFIELD)], false),
        (1, &[&JAILER], &[yours], false),
    ];
    for (n, (sources, others, lanterns, pays)) in cases.into_iter().enumerate() {
        let (mut game, _, ids, _) = game(sources, others, lanterns, false);
        let offered = ids.iter().any(|id| abilities(&game).contains(id));
        assert_eq!(offered, pays || n == 2, "case {n}: offered whatever the mana, as every mana ability");
        let cx = cx(&mut game);
        let green = mana("{G}");
        assert_eq!(available(&cx, YOU).covers(&green), pays, "case {n}");
        assert_eq!(available_in_public(&cx, YOU, THEM, SourceKinds::NONE).covers(&green), pays, "case {n}: a graveyard is public");
        // One mana in, one mana out: it adds a color and no amount.
        assert!(!available(&cx, YOU).covers(&mana("{2}")), "case {n}");
    }
}

/// A cost the pool covers is paid from it at once for a seat with auto-mana, the lantern neither asked about nor spent; a seat without
/// it is asked, as for any mana ability it could activate.
#[test]
fn a_covered_cost_leaves_the_lantern_alone_under_auto_mana() {
    for manual in [false, true] {
        let (mut game, _, lanterns, spell) = game(0, &[&GREEN], &[(YOU, Zone::graveyard(YOU))], manual);
        let green = abilities(&game)[0];
        take(&mut game, ActionKind::ActivateAbility, green, None);
        take(&mut game, ActionKind::CastSpell, spell, None);
        assert_eq!(asked(&game).1, manual);
        if manual {
            assert_eq!(abilities(&game), [lanterns[0]]);
        }
        assert_eq!(game.state.zone(Zone::graveyard(YOU)).len(), 1);
    }
}
