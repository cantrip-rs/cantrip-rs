//! "You may cast this spell as though it had flash if X is 3 or less" (`CardDef::flash_if_x_at_most`, CR 107.3a, 307.5, 601.3b),
//! over test cards: the X announced is bounded where that permission is what lets the spell be cast now, and only there.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static FILLER: CardDef = CardDef { name: "Flash X Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

static SCRUTINY: CardDef = CardDef {
    name: "Flash X Test Scrutiny",
    cost: mana("{X}{U}"),
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[], nothing),
    flash_if_x_at_most: Some(3),
    ..CardDef::BLANK
};

/// "You may cast spells as though they had flash."
static ORRERY: CardDef = CardDef {
    name: "Flash X Test Orrery",
    types: TypeSet::of(&[CardType::Artifact]),
    flash_rules: &[|_, asker, _, caster| caster == asker.controller],
    ..CardDef::BLANK
};

/// "You may cast spells from the top of your library. If you cast a spell this way, you may cast it as though it had flash."
fn top_of_your_library(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.state().zone(Zone::library(caster)).first() == Some(&spell)
}
static ELSHA: CardDef = CardDef {
    name: "Flash X Test Elsha",
    types: TypeSet::of(&[CardType::Artifact]),
    play_rules: &[PlayRule::LibraryTopSpells(|_, _, _| true, None)],
    flash_rules: &[top_of_your_library],
    ..CardDef::BLANK
};

/// "Creature spells you control are Spirits": something a spell could be that its card is not, so every spell is judged on the
/// stack it would be on (`SpellsAsCast`).
static BANNER: CardDef = CardDef {
    name: "Flash X Test Banner",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(
        Layer::Type,
        |q, _, affected, so_far| so_far.is(CardType::Creature) && q.state().obj(affected).zone.is(ZoneKind::Stack),
        |_, _, c| c.subtypes = c.subtypes.with(Subtype::Spirit),
        "Creature spells you control are Spirits.",
    )
    .everywhere()],
    ..CardDef::BLANK
};

/// Whether the sorcery, in `zone` of yours with `permanents` of yours on the battlefield, is offered in `active`'s main phase
/// with mana for an X of 4, and then the greatest X of 3 and 4 it can be announced for.
fn most(permanents: &[&'static CardDef], zone: Zone, active: PlayerId) -> Option<u32> {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &SCRUTINY, &ORRERY, &ELSHA, &BANNER])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    let mut put = |def: &'static CardDef, zone: Zone| {
        let id = g.state.push_obj(Obj::new(table.id_of(def), YOU, zone));
        if zone.is(ZoneKind::Library) { g.state.zone_insert(zone, 0, id) } else { g.state.zone_push(zone, id) }
        id
    };
    let sorcery = put(&SCRUTINY, zone);
    let source = put(&FILLER, Zone::BATTLEFIELD);
    for &def in permanents {
        put(def, Zone::BATTLEFIELD);
    }
    g.state.see_statics();
    g.state.update_turn(|t| {
        t.active = active;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.add_mana(YOU, Mana::U, 5, source, None, ManaLasts::Step, false);
    g.run();
    let r = g.pending().cloned().expect("priority");
    let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
    let option = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(sorcery))?.clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    g.run();
    let r = g.pending().cloned().expect("the announcement of X");
    assert!(matches!(r.kind, RequestKind::PayCosts { announcing: true, .. }), "{:?}", r.kind);
    [4, 3].into_iter().find(|&x| g.answer(r.id, r.player, Answer::Announce(x)).is_ok())
}

#[test]
fn x_is_at_most_3_only_where_that_permission_is_needed() {
    let hand = Zone::hand(YOU);
    assert_eq!(most(&[], hand, THEM), Some(3), "cast by its own permission");
    assert_eq!(most(&[], hand, YOU), Some(4), "cast as a sorcery is");
    assert_eq!(most(&[&ORRERY], hand, THEM), Some(4), "cast by another permission");
}

/// CR 601.3: a permission for the spells cast from the top of a library is about where the card is cast from, so it holds of the
/// cast though the spell is on the stack by then, and though every spell is judged there.
#[test]
fn a_flash_permission_for_a_zone_is_judged_before_the_card_moves() {
    let top = Zone::library(YOU);
    assert_eq!(most(&[], top, THEM), None, "nothing lets it be cast from there");
    assert_eq!(most(&[&ELSHA], top, THEM), Some(4));
    assert_eq!(most(&[&ELSHA, &BANNER], top, THEM), Some(4));
    assert_eq!(most(&[&ELSHA], Zone::hand(YOU), THEM), Some(3), "a card in hand is not cast this way");
}
