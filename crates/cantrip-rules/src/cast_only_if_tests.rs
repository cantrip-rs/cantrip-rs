//! "Cast this spell only ..." (CR 601.3, `CardDef::cast_only_if`) is judged of the face that is cast, for only the
//! characteristics the spell would have are looked at (CR 601.3e, 709.3a, 716.3a), over test cards: a restriction on an
//! Adventurer card leaves its Adventure to be cast (Twice Upon a Time), one on the Adventure leaves the card, and one on a
//! card says nothing of the face-down spell it may be cast as (CR 708.4).

use crate::actions::payable_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn never(_: &dyn Query, _: &Asker) -> bool {
    false
}

const FREE: CardDef = CardDef { cost: ManaCost::ZERO, has_cost: true, types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), ..CardDef::BLANK };
const TALE: CardDef =
    CardDef { cost: ManaCost::ZERO, has_cost: true, types: TypeSet::of(&[CardType::Sorcery]), spell: Some(SpellDef::MODAL), ..CardDef::BLANK };

static OPEN_TALE: CardDef = CardDef { name: "Cast Only If Test Tale", ..TALE };
static BARRED_TALE: CardDef = CardDef { name: "Cast Only If Test Barred Tale", cast_only_if: Some(never), ..TALE };
static OPEN: CardDef = CardDef { name: "Cast Only If Test Open", adventure: Some(&OPEN_TALE), ..FREE };
static BARRED_CARD: CardDef = CardDef { name: "Cast Only If Test Barred Card", adventure: Some(&OPEN_TALE), cast_only_if: Some(never), ..FREE };
static BARRED_ADVENTURE: CardDef = CardDef { name: "Cast Only If Test Barred Adventure", adventure: Some(&BARRED_TALE), ..FREE };
static BARRED_MORPH: CardDef = CardDef {
    name: "Cast Only If Test Barred Morph",
    cast_only_if: Some(never),
    ways: &[face_down_way(WayKind::Morph, Cost::mana(ManaCost::ZERO), "Morph {0}")],
    ..FREE
};

fn any_spell(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}
/// "You may cast spells from the top of your library" (CR 601.3).
static LIBRARY: CardDef = CardDef {
    name: "Cast Only If Test Library",
    types: TypeSet::of(&[CardType::Artifact]),
    play_rules: &[PlayRule::LibraryTopSpells(any_spell, None)],
    ..CardDef::BLANK
};

/// The ways `card` may be cast from `zone` in your main phase, by number, with the LIBRARY on the battlefield and {3} in your
/// pool, which a face-down spell costs.
fn ways(card: &'static CardDef, zone: Zone) -> Vec<u8> {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&OPEN_TALE, &BARRED_TALE, &OPEN, &BARRED_CARD, &BARRED_ADVENTURE, &BARRED_MORPH, &LIBRARY])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let mut put = |def, zone| {
        let id = game.state.push_obj(Obj::new(table.id_of(def), YOU, zone));
        game.state.zone_push(zone, id);
        id
    };
    let library = put(&LIBRARY, Zone::BATTLEFIELD);
    let card = put(card, zone);
    game.state.add_mana(YOU, Mana::C, 3, library, None, ManaLasts::Step, false);
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    game.state.frame_push(Frame::new(FrameKind::Priority));
    let frame = game.state.agenda.len() - 1;
    let mut cx = Cx { g: &mut game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    payable_options(&mut cx, YOU).iter().filter(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).map(|o| o.index).collect()
}

#[test]
fn a_restriction_on_one_face_leaves_the_other_to_be_cast() {
    for zone in [Zone::hand(YOU), Zone::library(YOU)] {
        assert_eq!(ways(&OPEN, zone), [0, WAY_ADVENTURE], "no restriction, {zone:?}");
        assert_eq!(ways(&BARRED_CARD, zone), [WAY_ADVENTURE], "a restriction on the card, {zone:?}");
        assert_eq!(ways(&BARRED_ADVENTURE, zone), [0], "a restriction on the Adventure, {zone:?}");
    }
}

#[test]
fn a_restriction_on_a_card_says_nothing_of_its_face_down_spell() {
    assert_eq!(ways(&BARRED_MORPH, Zone::hand(YOU)), [1]);
}
