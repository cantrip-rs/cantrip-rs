//! A replacement effect as an ability an object is given (`AbilityDef::Replacement`, CR 613.1f, 614.1): it functions as a printed
//! one does wherever its object has it, a card in a graveyard included (dredge, CR 702.52a); each instance is an effect of its own
//! (CR 113.2c, 616.1); and it comes and goes as any given ability does (CR 613.7). Over test cards that give, and the printed Dakmor
//! Salvage and Yixlid Jailer.

use crate::given_words_tests::{change, cx, game_with, put, put_in, real, BEAR, YOU};
use crate::{Cx, Game};
use cantrip_api::*;
use cantrip_mechanics::{dredge, prevention, statics};
use cantrip_state::{Frame, FrameKind};

const THEM: PlayerId = PlayerId(1);

fn land_card_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::graveyard(q.controller(source)) && so_far.is(CardType::Land)
}

/// "Land cards in your graveyard have dredge 2."
static BLOOM: CardDef = CardDef {
    name: "Given Replacement Bloom",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(7),
    statics: &[static_ability(Layer::Ability, land_card_in_your_graveyard, statics::has_delayed_ability::<0>, "Land cards in your graveyard have dredge 2.").everywhere()],
    delayed: &[dredge::ability::<2>("Dredge 2")],
    ..CardDef::BLANK
};
static LAND: CardDef = CardDef { name: "Given Replacement Land", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn your_draw(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d) if d.player == asker.controller)
}

fn not_drawn(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Draw(d) = proposal {
        d.replaced = true;
    }
}

/// One life, or 100 where "Goblin" in the ability's text has been changed to "Elf" (CR 612.1).
fn gain(g: &mut dyn cantrip_api::Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let changed = g.words(asker.source).subtype(Subtype::Goblin) == Subtype::Elf;
    g.gain_life(asker.controller, if changed { 100 } else { 1 });
    Vec::new()
}

/// This object being put into a graveyard.
fn this_leaves(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == asker.source && z.to.is(ZoneKind::Graveyard))
}

fn to_exile(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.to = Zone::exile(z.to.player);
    }
}

fn damage_to_you(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target == Target::Player(asker.controller))
}

fn twice_the_damage(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount *= 2;
    }
}

fn your_mana(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ManaProduction(m) if m.player == asker.controller)
}

fn twice_the_mana(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ManaProduction(m) = proposal {
        for n in &mut m.mana.0 {
            *n *= 2;
        }
    }
}

const GAIN: u8 = 0;
const DOUBLE_DRAW: u8 = 1;
const EXILE: u8 = 2;
const DAMAGE: u8 = 3;
const MANA: u8 = 4;
const EVERYWHERE: u8 = 5;
const SHIELDED: u8 = 6;
const ARMORED: u8 = 7;

/// 1, or 3 where "Goblin" in the ability's text has been changed to "Elf" (CR 612.1).
fn armor(q: &dyn Query, asker: &Asker, _: &DamageEvent) -> u32 {
    if q.words(asker.source).subtype(Subtype::Goblin) == Subtype::Elf { 3 } else { 1 }
}

/// A card that lists one of each to give.
static LISTER: CardDef = CardDef {
    name: "Given Replacement Lister",
    types: TypeSet::of(&[CardType::Enchantment]),
    delayed: &[
        given_replacement(replacement(ReplacementKind::Draw, your_draw, not_drawn, "gains Goblin life instead").then(gain), "If you would draw a card, gain Goblin life instead."),
        given_replacement(replacement(ReplacementKind::Draw, your_draw, not_drawn, "draws two cards instead").draws(2), "If you would draw a card, draw two cards instead."),
        given_replacement(replacement(ReplacementKind::ZoneChange, this_leaves, to_exile, "exiles it"), "If this creature would die, exile it instead."),
        given_replacement(replacement(ReplacementKind::Damage, damage_to_you, twice_the_damage, "twice that much"), "If a source would deal damage to you, it deals double that damage instead."),
        given_replacement(replacement(ReplacementKind::ManaProduction, your_mana, twice_the_mana, "twice that much"), "If you tap a permanent for mana, it produces twice as much of that mana instead."),
        given_replacement(replacement(ReplacementKind::ZoneChange, this_leaves, to_exile, "exiles it").own_everywhere(), "If this card would be put into a graveyard from anywhere, exile it instead."),
        given_prevention(prevention::ALL_DAMAGE_TO_THIS, "Prevent all damage that would be dealt to this creature."),
        given_prevention(
            PreventionDef { hint: "prevents 1 Goblin damage", applies: prevention::damage_to_this, amount: PreventionAmount::Specific(armor), then: Some(gain) },
            "If a source would deal damage to this creature, prevent 1 Goblin damage of it. You gain Goblin life.",
        ),
    ],
    ..CardDef::BLANK
};

fn bears_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.name == BEAR.name && q.controller(affected) == q.controller(source)
}

/// "Bears you control have 'If you would draw a card, gain Goblin life instead.'"
static GIVER: CardDef = CardDef {
    name: "Given Replacement Giver",
    statics: &[static_ability(Layer::Ability, bears_you_control, statics::has_delayed_ability::<0>, "Bears you control have \"If you would draw a card, gain Goblin life instead.\"")],
    ..LISTER
};

fn game() -> Game {
    game_with(&[&BLOOM, &LAND, &LISTER, &GIVER, &SLEEP, &COUNTERS])
}

/// Has `player` draw `count` cards (`answered`).
fn draw(g: &mut Game, player: PlayerId, count: u32, answers: &[(PlayerId, Answer)]) -> Option<RequestKind> {
    answered(g, answers, |cx| {
        crate::ops::draw_cards(cx, player, count);
    })
}

/// Runs `f`, the questions answered with `answers` in order; the question left unanswered, if any, `f` then undone.
fn answered(g: &mut Game, answers: &[(PlayerId, Answer)], f: impl FnOnce(&mut Cx)) -> Option<RequestKind> {
    let (mark, log) = (g.state.mark(), g.log.len());
    g.state.frame_push(Frame::new(FrameKind::Settle));
    let frame = g.state.agenda.len() - 1;
    let answers: Vec<_> = answers.iter().cloned().map(|(p, a)| (Some(p), a)).collect();
    let given = answers.len();
    g.state.update_frame(frame, |f| f.answers = answers);
    let mut cx = Cx { frame, ..cx(g) };
    f(&mut cx);
    let read = cx.cursor;
    let pending = g.state.agenda[frame].pending.as_ref().map(|r| r.kind.clone());
    assert!(pending.is_some() || read == given, "every answer was asked for");
    g.state.frame_remove(frame);
    if pending.is_some() {
        g.state.rollback(mark);
        g.log.truncate(log);
    }
    pending
}

/// Hand, library and graveyard.
fn zones(g: &Game, player: PlayerId) -> (usize, usize, usize) {
    let n = |zone| g.state.zone(zone).len();
    (n(Zone::hand(player)), n(Zone::library(player)), n(Zone::graveyard(player)))
}

fn is_dredge(asked: &Option<RequestKind>, card: ObjectId, n: u8) -> bool {
    matches!(asked, Some(RequestKind::May { source, purpose: Purpose::Ask(q) }) if *source == card && q.verb == "Dredge" && q.amount == n)
}

fn orders(asked: &Option<RequestKind>) -> usize {
    match asked {
        Some(RequestKind::ChooseReplacement { sources, .. }) => sources.len(),
        _ => 0,
    }
}

const YES: (PlayerId, Answer) = (YOU, Answer::Yes);
const NO: (PlayerId, Answer) = (YOU, Answer::No);

/// CR 702.52a, 613.1f: a land card in your graveyard has the dredge it is given - its owner may mill two and return it instead of
/// drawing; no other card there does, nor one in an opponent's graveyard.
#[test]
fn a_card_in_a_graveyard_is_given_dredge() {
    let mut g = game();
    put(&mut g, &BLOOM);
    put_in(&mut g, &BEAR, Zone::graveyard(YOU));
    let theirs = put_in(&mut g, &LAND, Zone::graveyard(THEM));
    g.state.update_obj(theirs, |o| (o.owner, o.controller) = (THEM, THEM));
    let (hand, library, _) = zones(&g, YOU);
    assert_eq!(draw(&mut g, YOU, 1, &[]), None, "no land card there yet");
    assert_eq!(draw(&mut g, THEM, 1, &[]), None, "\"your graveyard\"");
    let land = put_in(&mut g, &LAND, Zone::graveyard(YOU));
    let asked = draw(&mut g, YOU, 1, &[]);
    assert!(is_dredge(&asked, land, 2), "{asked:?}");
    assert_eq!(draw(&mut g, YOU, 1, &[NO]), None);
    assert_eq!(zones(&g, YOU), (hand + 2, library - 2, 2), "declined, the draw goes on");
    assert_eq!(draw(&mut g, YOU, 1, &[YES]), None);
    assert_eq!(zones(&g, YOU), (hand + 3, library - 4, 3), "two milled, the land returned");
    assert!(g.state.obj(land).became.is_some_and(|id| g.state.obj(id).zone == Zone::hand(YOU)));
}

/// CR 702.52a, 108.2b: dredge is a card's in a graveyard. A token still there, as one sacrificed by the effect that then draws is,
/// is no card: neither the dredge it copies nor one given to land cards replaces the draw.
#[test]
fn a_token_in_a_graveyard_does_not_dredge() {
    let mut g = game();
    put(&mut g, &BLOOM);
    let salvage = real(&g, "Dakmor Salvage");
    let token = put_in(&mut g, salvage, Zone::graveyard(YOU));
    assert_eq!(orders(&draw(&mut g, YOU, 1, &[])), 2);
    g.state.update_obj(token, |o| o.token = true);
    assert_eq!(draw(&mut g, YOU, 1, &[]), None);
}

/// CR 702.52b: with fewer cards in the library than the number, it replaces nothing.
#[test]
fn a_given_dredge_needs_that_many_cards_in_the_library() {
    for (left, asks) in [(2, true), (1, false)] {
        let mut g = game();
        put(&mut g, &BLOOM);
        let land = put_in(&mut g, &LAND, Zone::graveyard(YOU));
        while g.state.zone(Zone::library(YOU)).len() > left {
            let top = g.state.library_top(YOU).expect("a card");
            g.state.zone_remove(Zone::library(YOU), top);
        }
        assert_eq!(is_dredge(&draw(&mut g, YOU, 1, &[]), land, 2), asks, "{left} left");
    }
}

/// CR 113.2c, 616.1: the dredge Dakmor Salvage prints and each it is given are effects of their own, which its owner chooses among;
/// one declined leaves the others.
#[test]
fn each_instance_is_its_own_choice_beside_a_printed_one() {
    let mut g = game();
    let salvage = real(&g, "Dakmor Salvage");
    let salvage = put_in(&mut g, salvage, Zone::graveyard(YOU));
    assert!(is_dredge(&draw(&mut g, YOU, 1, &[]), salvage, 2), "the printed one alone");
    put(&mut g, &BLOOM);
    assert_eq!(orders(&draw(&mut g, YOU, 1, &[])), 2);
    put(&mut g, &BLOOM);
    assert_eq!(orders(&draw(&mut g, YOU, 1, &[])), 3);
    let first = (YOU, Answer::Index(0));
    // Declined, one after another: two left to order, then one, which is asked about, and the draw goes on.
    assert_eq!(orders(&draw(&mut g, YOU, 1, &[first.clone(), NO])), 2);
    assert!(is_dredge(&draw(&mut g, YOU, 1, &[first.clone(), NO, first.clone(), NO]), salvage, 2));
    let (hand, library, _) = zones(&g, YOU);
    assert_eq!(draw(&mut g, YOU, 1, &[first.clone(), NO, first.clone(), NO, NO]), None);
    assert_eq!(zones(&g, YOU), (hand + 1, library - 1, 1));
    // The last of the three taken.
    assert_eq!(draw(&mut g, YOU, 1, &[(YOU, Answer::Index(2)), YES]), None);
    assert_eq!(zones(&g, YOU), (hand + 2, library - 3, 2));
}

/// CR 613.7: "cards in graveyards lose all abilities" takes the dredge given before it and what a card prints, not the dredge
/// given after it; and what is given ends as its source leaves (CR 611.3b).
#[test]
fn a_loss_of_all_abilities_takes_what_was_given_before_it() {
    for jailer_first in [true, false] {
        let mut g = game();
        let (salvage, jailer) = (real(&g, "Dakmor Salvage"), real(&g, "Yixlid Jailer"));
        let salvage = put_in(&mut g, salvage, Zone::graveyard(YOU));
        if jailer_first {
            put(&mut g, jailer);
        }
        let bloom = put(&mut g, &BLOOM);
        if !jailer_first {
            put(&mut g, jailer);
        }
        let asked = draw(&mut g, YOU, 1, &[]);
        assert_eq!(is_dredge(&asked, salvage, 2), jailer_first, "{asked:?}");
        assert_eq!(asked.is_some(), jailer_first);
        crate::ops::return_to_hand(&mut cx(&mut g), &[bloom]);
        assert_eq!(draw(&mut g, YOU, 1, &[]), None, "gone with what gave it");
    }
}

/// A resolved effect gives a card in a graveyard dredge for its duration (CR 611.2c), and "you" is the graveyard's owner,
/// whoever made the effect (CR 109.5, 108.4a).
#[test]
fn a_resolved_effect_gives_a_card_in_a_graveyard_dredge() {
    let mut g = game();
    let source = put(&mut g, &LISTER);
    let bear = put_in(&mut g, &BEAR, Zone::graveyard(THEM));
    g.state.update_obj(bear, |o| (o.owner, o.controller) = (THEM, THEM));
    let ability = AbilityRef::delayed(g.cards.id_of(&BLOOM), 0);
    cantrip_api::Game::add_effect(&mut cx(&mut g), source, bear, EffectKind::AddAbility(ability), Duration::EndOfTurn);
    assert_eq!(draw(&mut g, YOU, 1, &[]), None);
    assert!(is_dredge(&draw(&mut g, THEM, 1, &[]), bear, 2));
    let hand = zones(&g, THEM).0;
    assert_eq!(draw(&mut g, THEM, 1, &[(THEM, Answer::Yes)]), None);
    assert_eq!((zones(&g, THEM).0, zones(&g, THEM).2), (hand + 1, 2));
}

fn give(g: &mut Game, source: ObjectId, to: ObjectId, index: u8) {
    let ability = AbilityRef::delayed(g.cards.id_of(&LISTER), index);
    cantrip_api::Game::add_effect(&mut cx(g), source, to, EffectKind::AddAbility(ability), Duration::Indefinite);
}

/// A permanent's given replacement applies while it is on the battlefield and has it, "you" being its controller; each of two
/// "draw two cards instead" applies once (CR 614.5), its own draws meeting the other alone.
#[test]
fn a_permanent_is_given_a_replacement() {
    let mut g = game();
    let lister = put(&mut g, &LISTER);
    let bear = put(&mut g, &BEAR);
    give(&mut g, lister, bear, DOUBLE_DRAW);
    let hand = zones(&g, YOU).0;
    assert_eq!(draw(&mut g, YOU, 1, &[]), None);
    assert_eq!(zones(&g, YOU).0, hand + 2);
    give(&mut g, lister, bear, DOUBLE_DRAW);
    assert_eq!(draw(&mut g, YOU, 1, &[(YOU, Answer::Index(1))]), None, "two instances to order, once");
    assert_eq!(zones(&g, YOU).0, hand + 6);
    cantrip_api::Game::add_effect(&mut cx(&mut g), lister, bear, EffectKind::LoseAllAbilities, Duration::Indefinite);
    assert_eq!(draw(&mut g, YOU, 1, &[]), None);
    assert_eq!(zones(&g, YOU).0, hand + 7, "a newer loss of all abilities takes them (CR 613.7)");
    give(&mut g, lister, bear, DOUBLE_DRAW);
    assert_eq!(draw(&mut g, YOU, 1, &[]), None);
    assert_eq!(zones(&g, YOU).0, hand + 9, "one given since stays");
}

/// The other kinds of event: a creature that would die, damage, mana, and a card's own move from any zone (CR 113.6b).
#[test]
fn a_given_replacement_replaces_any_kind_of_event() {
    let mut g = game();
    let lister = put(&mut g, &LISTER);
    let bear = put(&mut g, &BEAR);
    give(&mut g, lister, bear, DAMAGE);
    give(&mut g, lister, bear, MANA);
    let life = g.state.player(YOU).life;
    crate::ops::damage(&mut cx(&mut g), lister, Target::Player(YOU), 3, false);
    assert_eq!(g.state.player(YOU).life, life - 6);
    let mut mana = ManaPool::default();
    mana.0[Mana::G as usize] = 1;
    let production = ManaProduction { permanent: lister, player: YOU, to: YOU, mana, restriction: None, lasts: ManaLasts::Step, tapped: true };
    assert_eq!(crate::replace::mana_production(&mut cx(&mut g), production).mana.0[Mana::G as usize], 2);
    let outcomes = crate::replace::mana_outcomes(&cx(&mut g), production);
    assert_eq!(outcomes.iter().map(|m| m.mana.0[Mana::G as usize]).collect::<Vec<_>>(), [2], "what it could make agrees (CR 106.7)");
    let exiled = |g: &Game| g.state.zone(Zone::exile(YOU)).len();
    give(&mut g, lister, bear, EXILE);
    cantrip_api::Game::destroy(&mut cx(&mut g), bear);
    assert_eq!((exiled(&g), zones(&g, YOU).2), (1, 0));
    let card = put_in(&mut g, &BEAR, Zone::exile(YOU));
    give(&mut g, lister, card, EVERYWHERE);
    crate::ops::move_together(&mut cx(&mut g), &[crate::ops::Moving::to(card, Zone::graveyard(YOU))], ZoneReason::Other);
    assert_eq!((exiled(&g), zones(&g, YOU).2), (2, 0));
}

/// The damage 5 from `source` to `to` leaves on it.
fn dealt(g: &mut Game, source: ObjectId, to: ObjectId) -> u32 {
    let before = g.state.obj(to).damage;
    crate::ops::damage(&mut cx(g), source, Target::Object(to), 5, false);
    g.state.obj(to).damage - before
}

/// CR 613.1f, 615.1: a prevention effect given to a creature is that creature's ability: it prevents the damage to it and not to
/// another, a later loss of all abilities takes it, and one given since stays (CR 613.7).
#[test]
fn a_creature_is_given_a_prevention_effect() {
    let mut g = game();
    let (lister, bear, other) = (put(&mut g, &LISTER), put(&mut g, &BEAR), put(&mut g, &BEAR));
    assert_eq!(dealt(&mut g, lister, bear), 5);
    give(&mut g, lister, bear, SHIELDED);
    assert_eq!((dealt(&mut g, lister, bear), dealt(&mut g, lister, other)), (0, 5));
    cantrip_api::Game::add_effect(&mut cx(&mut g), lister, bear, EffectKind::LoseAllAbilities, Duration::Indefinite);
    assert_eq!(dealt(&mut g, lister, bear), 5);
    give(&mut g, lister, bear, SHIELDED);
    assert_eq!(dealt(&mut g, lister, bear), 0);
}

/// CR 113.2c, 615.10, 615.5, 612.3: each instance prevents its amount of each source's damage and does the rest of what it says, in
/// the words of the text that gave it.
#[test]
fn each_instance_of_a_given_prevention_effect_applies_in_the_giving_words() {
    let mut g = game();
    let (lister, bear) = (put(&mut g, &LISTER), put(&mut g, &BEAR));
    give(&mut g, lister, bear, ARMORED);
    let life = g.state.player(YOU).life;
    assert_eq!((dealt(&mut g, lister, bear), g.state.player(YOU).life - life), (4, 1));
    // The words an effect was made with (CR 611.2c), whatever has changed the creature's since.
    change(&mut g, bear, Subtype::Goblin, Subtype::Elf);
    assert_eq!((dealt(&mut g, lister, bear), g.state.player(YOU).life - life), (4, 2));
    change(&mut g, lister, Subtype::Goblin, Subtype::Elf);
    give(&mut g, lister, bear, ARMORED);
    let mut left = 0;
    let asked = answered(&mut g, &[(YOU, Answer::Index(0))], |cx| {
        crate::ops::damage(cx, lister, Target::Object(bear), 5, false);
        left = cx.s().obj(bear).damage - 8;
    });
    assert_eq!((asked, left, g.state.player(YOU).life - life), (None, 1, 103), "1 by the first instance, 3 by the second");
}

/// A copy effect's exception gives one too (CR 707.9a).
#[test]
fn a_copy_effects_exception_is_a_prevention_effect() {
    let mut g = game();
    let (lister, bear) = (put(&mut g, &LISTER), put(&mut g, &BEAR));
    let copy = Copiable::of(g.cards.id_of(&BEAR)).with_ability(AbilityRef::delayed(g.cards.id_of(&LISTER), SHIELDED));
    g.state.update_obj(bear, |o| o.copy = Some(copy));
    assert_eq!(dealt(&mut g, lister, bear), 0);
}

/// CR 612.3: it is asked in the words of the text that gave it - a static ability's source's now, a resolved effect's as it was
/// made - whatever has changed its object's own.
#[test]
fn a_given_replacement_reads_the_giving_text() {
    for (on_the_giver, life) in [(true, 100), (false, 1)] {
        let mut g = game();
        let giver = put(&mut g, &GIVER);
        let bear = put(&mut g, &BEAR);
        change(&mut g, if on_the_giver { giver } else { bear }, Subtype::Goblin, Subtype::Elf);
        let before = i32::from(g.state.player(YOU).life);
        assert_eq!(draw(&mut g, YOU, 1, &[]), None);
        assert_eq!(i32::from(g.state.player(YOU).life) - before, life);
    }
    let mut g = game();
    let lister = put(&mut g, &LISTER);
    let bear = put(&mut g, &BEAR);
    give(&mut g, lister, bear, GAIN);
    change(&mut g, lister, Subtype::Goblin, Subtype::Elf);
    let before = i32::from(g.state.player(YOU).life);
    assert_eq!(draw(&mut g, YOU, 1, &[]), None);
    assert_eq!(i32::from(g.state.player(YOU).life) - before, 1, "the words the effect was made with (CR 611.2c)");
}

/// One a copy effect's exception adds (CR 707.9a) is the copy's own.
#[test]
fn a_copy_effects_exception_is_one() {
    let mut g = game();
    let bear = put(&mut g, &BEAR);
    let mut copy = Copiable::of(g.cards.id_of(&BEAR));
    copy = copy.with_ability(AbilityRef::delayed(g.cards.id_of(&LISTER), DOUBLE_DRAW));
    g.state.update_obj(bear, |o| o.copy = Some(copy));
    let hand = zones(&g, YOU).0;
    assert_eq!(draw(&mut g, YOU, 1, &[]), None);
    assert_eq!(zones(&g, YOU).0, hand + 2);
}

fn this_enters(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == asker.source && z.to.is(ZoneKind::Battlefield))
}

fn enters_tapped(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.tapped = true;
    }
}

fn bears(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.name == BEAR.name
}

/// "Bears have 'This creature enters tapped.'"
static SLEEP: CardDef = CardDef {
    name: "Given Replacement Sleep",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, bears, statics::has_delayed_ability::<0>, "Bears have \"This creature enters tapped.\"")],
    delayed: &[given_replacement(replacement(ReplacementKind::ZoneChange, this_enters, enters_tapped, "enters tapped").own_everywhere(), "This creature enters tapped.")],
    ..CardDef::BLANK
};

/// CR 614.12: a permanent about to enter has what the static abilities there would give it on the battlefield.
#[test]
fn an_entering_permanents_given_replacement_applies_to_its_entry() {
    for gives in [true, false] {
        let mut g = game();
        if gives {
            put(&mut g, &SLEEP);
        }
        let bear = put_in(&mut g, &BEAR, Zone::hand(YOU));
        let entering = Entering::new(bear, YOU);
        let moving = crate::ops::Moving { entering: Some(entering), ..crate::ops::Moving::to(bear, Zone::BATTLEFIELD) };
        let there = crate::ops::move_together(&mut cx(&mut g), &[moving], ZoneReason::Other)[0];
        assert_eq!(g.state.obj(there).tapped, gives);
    }
}

/// CR 707.9a, 614.12: "enter as a copy of [a Bear], except it has 'This creature enters tapped.'"
#[test]
fn a_copy_exception_applies_to_the_entry_it_is_part_of() {
    for excepted in [true, false] {
        let mut g = game();
        let card = put_in(&mut g, &BEAR, Zone::hand(YOU));
        let mut copy = Copiable::of(g.cards.id_of(&BEAR));
        if excepted {
            copy = copy.with_ability(AbilityRef::delayed(g.cards.id_of(&SLEEP), 0));
        }
        let entering = Entering { copy: Some(copy), ..Entering::new(card, YOU) };
        let moving = crate::ops::Moving { entering: Some(entering), ..crate::ops::Moving::to(card, Zone::BATTLEFIELD) };
        let there = crate::ops::move_together(&mut cx(&mut g), &[moving], ZoneReason::Other)[0];
        assert_eq!(g.state.obj(there).tapped, excepted);
    }
}

fn bears_without_counters_if_tapped(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.name == BEAR.name && (!q.state().obj(source).tapped || !q.state().obj(affected).has_counters())
}

/// One more +1/+1 counter, or ten where "Goblin" in the ability's text has been changed to "Elf" (CR 612.1).
fn with_a_counter(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += if q.words(asker.source).subtype(Subtype::Goblin) == Subtype::Elf { 10 } else { 1 };
    }
}

/// "Bears have 'This creature enters with an additional +1/+1 counter on it.' As long as this enchantment is tapped, that is only
/// Bears with no counters on them."
static COUNTERS: CardDef = CardDef {
    name: "Given Replacement Counters",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, bears_without_counters_if_tapped, statics::has_delayed_ability::<0>, "Bears have \"This creature enters with an additional +1/+1 counter on it.\"")],
    delayed: &[given_replacement(replacement(ReplacementKind::ZoneChange, this_enters, with_a_counter, "enters with a counter").own_everywhere(), "This creature enters with an additional +1/+1 counter on it.")],
    ..CardDef::BLANK
};

/// The +1/+1 counters a Bear put onto the battlefield from your hand enters with (`answered`).
fn counters_entered_with(g: &mut Game, answers: &[(PlayerId, Answer)]) -> i32 {
    let bear = put_in(g, &BEAR, Zone::hand(YOU));
    let moving = crate::ops::Moving { entering: Some(Entering::new(bear, YOU)), ..crate::ops::Moving::to(bear, Zone::BATTLEFIELD) };
    let mut there = ObjectId::NONE;
    let asked = answered(g, answers, |cx| there = crate::ops::move_together(cx, &[moving], ZoneReason::Other)[0]);
    assert_eq!(asked, None);
    i32::from(g.state.obj(there).counters(CounterKind::PlusOne))
}

/// CR 614.5, 614.12: an instance applied to the entry stays itself as the permanent is judged again: one that ends with it - its
/// giver reaches only Bears with no counters - leaves the other its own opportunity, whichever comes first.
#[test]
fn an_instance_that_ends_during_the_entry_leaves_the_other_its_own() {
    for (tapped, first, counters) in [(None, 0, 2), (Some(0), 0, 2), (Some(0), 1, 1), (Some(1), 1, 2), (Some(1), 0, 1)] {
        let mut g = game();
        let givers = [put(&mut g, &COUNTERS), put(&mut g, &COUNTERS)];
        if let Some(k) = tapped {
            g.state.update_obj(givers[k], |o| o.tapped = true);
        }
        assert_eq!(counters_entered_with(&mut g, &[(YOU, Answer::Index(first))]), counters, "{tapped:?} {first}");
    }
}

/// CR 612.3, 614.12: an entering permanent's given replacement is asked in the words of the text that gives it there.
#[test]
fn an_entering_permanents_given_replacement_reads_the_giving_text() {
    let mut g = game();
    let giver = put(&mut g, &COUNTERS);
    assert_eq!(counters_entered_with(&mut g, &[]), 1);
    change(&mut g, giver, Subtype::Goblin, Subtype::Elf);
    assert_eq!(counters_entered_with(&mut g, &[]), 10);
}
