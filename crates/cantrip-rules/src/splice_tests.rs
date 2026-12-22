//! Splice (CR 702.47) over test cards: each text spliced onto a spell is carried out after the spell's own instructions, with the
//! targets chosen for it (CR 702.47b, 702.47d, 608.2c) - onto a plain, a modal and a fused spell, and a second copy of one card -
//! the instructions before it ended, and a card whose text can't be given its targets can't be spliced (CR 702.47b).

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static LAND: CardDef = CardDef { name: "Splice Test Land", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn player(_: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Player(_))
}

fn creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Battlefield) && q.chars(id).is(CardType::Creature))
}

const ARCANE: CardDef = CardDef {
    cost: mana("{1}"),
    has_cost: true,
    types: TypeSet::of(&[CardType::Instant]),
    subtypes: SubtypeSet::of(&[Subtype::Arcane]),
    ..CardDef::BLANK
};

/// "This spell deals 1 damage to target player."
static SPARK: CardDef = CardDef { name: "Splice Test Spark", spell: spell(&[target(player)], effects::damage_first_target::<1>), ..ARCANE };

/// "This spell deals 2 damage to target player. Splice onto Arcane {1}"
static RAY: CardDef = CardDef { name: "Splice Test Ray", spell: spell(&[target(player)], effects::damage_first_target::<2>), splice: Some(mana("{1}")), ..ARCANE };

/// "This spell deals 2 damage to target creature. Splice onto Arcane {1}"
static HUNT: CardDef = CardDef { name: "Splice Test Hunt", spell: spell(&[target(creature)], effects::damage_first_target::<2>), splice: Some(mana("{1}")), ..ARCANE };

static CHOICES: ModalDef = modes(&[
    mode(effects::damage_first_target::<1>, "This spell deals 1 damage to target player.").targets(&[target(player)]),
    mode(effects::damage_first_target::<4>, "This spell deals 4 damage to target player.").targets(&[target(player)]),
    mode(effects::damage_first_target::<8>, "This spell deals 8 damage to target player.").targets(&[target(player)]),
])
.choose(2, 2);

/// "Choose two — This spell deals 1, 4 or 8 damage to target player."
static CHOICE: CardDef = CardDef { name: "Splice Test Choice", spell: Some(SpellDef::MODAL), modal: Some(&CHOICES), ..ARCANE };

static LEFT: CardDef = CardDef { name: "Splice Test Left", ..SPARK };
static RIGHT: CardDef = CardDef { name: "Splice Test Right", spell: spell(&[target(player)], effects::damage_first_target::<4>), ..ARCANE };
/// A split instant with fuse, both halves Arcane: 1 damage to target player, and 4 to target player.
static FUSED: CardDef = CardDef { name: "Splice Test Left // Right", cost: mana("{2}"), split: Some((&LEFT, &RIGHT)), fuse: true, ..ARCANE };

fn an_opponent_has_19_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|p| q.state().player(p).life == 19)
}

fn gain_five(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 5);
    Ok(())
}

/// "When an opponent has exactly 19 life, you gain 5 life."
static WATCHER: CardDef = CardDef {
    name: "Splice Test Watcher",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[state_triggered(an_opponent_has_19_life, gain_five, "When an opponent has exactly 19 life, you gain 5 life.")],
    ..CardDef::BLANK
};

/// Your main phase with priority and six mana in your pool.
fn game() -> Game {
    let defs: Vec<&'static CardDef> = vec![&LAND, &SPARK, &RAY, &HUNT, &CHOICE, &LEFT, &RIGHT, &FUSED, &WATCHER];
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new(defs)));
    let deck = || vec![table.id_of(&LAND); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    g.verify = true;
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.add_mana(YOU, Mana::C, 6, ObjectId::NONE, None, ManaLasts::Step, false);
    g
}

fn put(g: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, zone));
    g.state.zone_push(zone, id);
    id
}

/// How a cast is answered: its way, the modes, the cards spliced, and the player each target is, in the order asked.
#[derive(Default)]
struct Answers {
    way: u8,
    modes: Vec<u8>,
    splice: Vec<ObjectId>,
    targets: Vec<PlayerId>,
}

/// Casts `card` as `answers` says, then passes until the stack is empty: the cards the splice question listed as choosable, if it
/// was asked. Every target listed is asked for.
fn cast_and_resolve(g: &mut Game, card: ObjectId, answers: &Answers) -> Option<Vec<ObjectId>> {
    let mut targets = answers.targets.iter().map(|&p| Target::Player(p));
    let mut offered = None;
    let mut begun = false;
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { options } if !begun => {
                begun = true;
                let o = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card) && o.index == answers.way).expect("the cast is offered");
                let with = if o.target_candidates.is_empty() { Vec::new() } else { targets.by_ref().take(1).collect() };
                Answer::Act(Action { targets: with, ..Action::of(o) })
            }
            RequestKind::Priority { .. } if g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::ChooseModes { .. } => Answer::Modes(answers.modes.clone()),
            RequestKind::ChooseCards { purpose: Purpose::Splice, cards, rule, .. } => {
                offered = Some(cards.iter().copied().filter(|&c| rule.listed_card(c)).collect());
                Answer::Cards(answers.splice.clone())
            }
            RequestKind::ChooseTarget { .. } => Answer::Targets(vec![targets.next().expect("a target for each asked for")]),
            RequestKind::PayCosts { options, .. } => {
                let pay = options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("the pool pays it");
                Answer::Act(Action::of(pay))
            }
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
    assert_eq!(targets.next(), None, "every target was asked for");
    offered
}

fn life(g: &Game) -> (i32, i32) {
    (g.state.player(YOU).life, g.state.player(THEM).life)
}

/// CR 702.47b, 702.47d: two cards of one name spliced onto a spell are two texts, each with the target chosen for it.
#[test]
fn each_of_two_cards_of_one_name_acts_on_its_own_target() {
    let mut g = game();
    let spark = put(&mut g, &SPARK, Zone::hand(YOU));
    let rays = vec![put(&mut g, &RAY, Zone::hand(YOU)), put(&mut g, &RAY, Zone::hand(YOU))];
    cast_and_resolve(&mut g, spark, &Answers { splice: rays, targets: vec![THEM, YOU, THEM], ..Answers::default() });
    assert_eq!(life(&g), (18, 17), "1 to them, 2 to you, 2 to them");
}

/// CR 702.47d: a card spliced onto a spell of the same name still has a target of its own.
#[test]
fn a_card_spliced_onto_its_namesake_has_its_own_target() {
    let mut g = game();
    let ray = put(&mut g, &RAY, Zone::hand(YOU));
    let other = put(&mut g, &RAY, Zone::hand(YOU));
    assert_eq!(cast_and_resolve(&mut g, ray, &Answers { splice: vec![other], targets: vec![THEM, YOU], ..Answers::default() }), Some(vec![other]));
    assert_eq!(life(&g), (18, 18));
}

/// CR 700.2c, 702.47b: the targets of a modal spell's chosen modes come first, then the spliced text's.
#[test]
fn text_spliced_onto_a_modal_spell_follows_its_chosen_modes() {
    let mut g = game();
    let choice = put(&mut g, &CHOICE, Zone::hand(YOU));
    let ray = put(&mut g, &RAY, Zone::hand(YOU));
    cast_and_resolve(&mut g, choice, &Answers { modes: vec![0, 2], splice: vec![ray], targets: vec![YOU, THEM, YOU], ..Answers::default() });
    assert_eq!(life(&g), (17, 12), "1 and the spliced 2 to you, 8 to them");
}

/// CR 702.102d, 702.47b: a fused spell follows its left half's instructions, its right half's, then the spliced text's.
#[test]
fn text_spliced_onto_a_fused_spell_follows_both_halves() {
    let mut g = game();
    let fused = put(&mut g, &FUSED, Zone::hand(YOU));
    let ray = put(&mut g, &RAY, Zone::hand(YOU));
    cast_and_resolve(&mut g, fused, &Answers { way: WAY_FUSED, splice: vec![ray], targets: vec![YOU, THEM, YOU], ..Answers::default() });
    assert_eq!(life(&g), (17, 16), "1 and the spliced 2 to you, 4 to them");
}

/// CR 608.2c, 603.8: the spliced text follows the spell's own instructions, so a state true only between them is seen.
#[test]
fn a_state_true_only_before_the_spliced_text_triggers() {
    let mut g = game();
    put(&mut g, &WATCHER, Zone::BATTLEFIELD);
    let spark = put(&mut g, &SPARK, Zone::hand(YOU));
    let ray = put(&mut g, &RAY, Zone::hand(YOU));
    cast_and_resolve(&mut g, spark, &Answers { splice: vec![ray], targets: vec![THEM, THEM], ..Answers::default() });
    assert_eq!(life(&g), (25, 17), "they had exactly 19 life after the first instruction, and the ability triggered once");
}

/// CR 702.47b: a card whose text has no legal target can't be spliced, and with no other in hand nothing is asked.
#[test]
fn a_card_with_no_legal_target_cannot_be_spliced() {
    let mut g = game();
    let spark = put(&mut g, &SPARK, Zone::hand(YOU));
    put(&mut g, &HUNT, Zone::hand(YOU));
    assert_eq!(cast_and_resolve(&mut g, spark, &Answers { targets: vec![THEM], ..Answers::default() }), None);
    let mut g = game();
    put(&mut g, &HUNT, Zone::hand(YOU));
    let spark = put(&mut g, &SPARK, Zone::hand(YOU));
    let ray = put(&mut g, &RAY, Zone::hand(YOU));
    assert_eq!(cast_and_resolve(&mut g, spark, &Answers { targets: vec![THEM], ..Answers::default() }), Some(vec![ray]));
}
