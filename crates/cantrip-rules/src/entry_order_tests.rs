//! A permanent's own "enters tapped" and the other replacement effects that modify how it enters are applied in the order
//! the affected object's controller chooses (CR 614.12, 616.1), each judged again on the entry as the ones before left it
//! (CR 616.1f). Spelunking's ruling: "If a land has an ability that says it enters the battlefield tapped, you choose the
//! order in which that ability's effect and Spelunking's effect apply. This means you can choose to have the land enter
//! tapped or untapped." Over test cards: a land that enters tapped, and an enchantment whose "lands enter untapped" any
//! land meets.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// "This land enters tapped." (CR 614.1d)
fn enters_tapped(_: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.tapped = true;
    Ok(())
}

/// "Lands enter untapped." (CR 614.1d): every land entering, whether it would enter tapped or not as the event stands.
fn a_land_enters(q: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Battlefield) && q.chars(z.object).is(CardType::Land))
}

fn untapped(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.tapped = false;
    }
}

static FILLER: CardDef = CardDef { name: "Entry Order Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static TAPLAND: CardDef = CardDef {
    name: "Entry Order Tapland",
    has_cost: false,
    types: TypeSet::of(&[CardType::Land]),
    text: "This land enters tapped.",
    enters: Some(enters_tapped),
    ..CardDef::BLANK
};
static UNTAPPER: CardDef = CardDef {
    name: "Entry Order Untapper",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::ZoneChange, a_land_enters, untapped, "lands enter untapped")],
    ..CardDef::BLANK
};

/// "This land enters tapped." and riot (CR 702.136a).
static RIOT_TAPLAND: CardDef = CardDef { name: "Entry Order Riot Tapland", riot: true, ..TAPLAND };

/// A creature with no cost to pay and nothing of its own about how it enters.
static BEAR: CardDef = CardDef {
    name: "Entry Order Bear",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};

/// "... has riot" (CR 702.136a, layer 6): one more instance.
fn has_riot(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
    c.riot += 1;
}

fn creature_spell(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == id) && q.chars(id).is(CardType::Creature))
}

/// "Target creature spell gains riot": what a resolved effect gives a creature spell, as Domri, Chaos Bringer's "If that
/// mana is spent on a creature spell, it gains riot" does - "This creature has riot", granted from its `delayed` list.
fn gains_riot(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = g.state().target(item, 0).object()
        && g.target_legal(item, 0)
    {
        let ability = AbilityRef::delayed(g.state().obj(item.object).card, 0);
        g.add_effect(item.object, spell, EffectKind::AddAbility(ability), Duration::EndOfTurn);
    }
    Ok(())
}

static RIOT_GIVER: CardDef = CardDef {
    name: "Entry Order Riot Giver",
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[target(creature_spell)], gains_riot),
    delayed: &[granted_static(Layer::Ability, has_riot, "This creature has riot.")],
    ..CardDef::BLANK
};

/// "Copy target creature spell" (CR 707.10, Spider-Verse's kind): the copy becomes a token as it resolves (CR 608.3f).
fn copy_it(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = g.state().target(item, 0).object()
        && g.target_legal(item, 0)
    {
        g.copy_spell(spell, item.controller, false)?;
    }
    Ok(())
}

static COPIER: CardDef = CardDef {
    name: "Entry Order Copier",
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[target(creature_spell)], copy_it),
    ..CardDef::BLANK
};

/// "Target creature spell becomes an artifact in addition to its other types."
fn becomes_an_artifact(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = g.state().target(item, 0).object()
        && g.target_legal(item, 0)
    {
        g.add_effect(item.object, spell, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact])), Duration::Indefinite);
    }
    Ok(())
}

static ARTIFICER: CardDef = CardDef {
    name: "Entry Order Artificer",
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[target(creature_spell)], becomes_an_artifact),
    ..CardDef::BLANK
};

/// "Whenever an artifact enters, ..." (CR 603.6a): judged on the permanent as it arrives.
fn an_artifact_enters(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Artifact) => Fired::PLAIN,
        _ => None,
    }
}

fn gain_one(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    Ok(())
}

/// "Whenever an artifact enters, you gain 1 life."
static ARTIFACT_WATCHER: CardDef = CardDef {
    name: "Entry Order Artifact Watcher",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(cantrip_api::when(EventMask::ZONE_CHANGE, an_artifact_enters), gain_one, "Whenever an artifact enters, you gain 1 life.")],
    ..CardDef::BLANK
};

/// "Put target creature spell onto the battlefield under your control" - what Desertion does with the spell it counters
/// (CR 400.7: a new object, not the permanent that spell becomes as it resolves).
fn take_it(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = g.state().target(item, 0).object()
        && g.target_legal(item, 0)
    {
        g.put_onto_battlefield(spell, item.controller, false)?;
    }
    Ok(())
}

static TAKER: CardDef = CardDef {
    name: "Entry Order Taker",
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[target(creature_spell)], take_it),
    ..CardDef::BLANK
};

/// How much life the opponent of the player it enters under has lost, for "enters with ... counters" to read as it enters.
fn life_lost(q: &dyn Query, entering: &Entering) -> u32 {
    let state = q.state();
    state.opponents(entering.controller).map(|p| u32::try_from(20 - state.player(p).life).unwrap_or(0)).sum()
}

/// "This permanent enters with X +1/+1 counters on it", X the life lost: an ability of its own, as bloodthirst is (CR 702.54b).
const THIRST: AbilityDef = AbilityDef::EntersWith(EntersWithDef { counter: |_, _| CounterKind::PlusOne, count: life_lost, text: "Thirst X" });

/// A creature printing two instances of it (CR 702.54c).
static THIRSTY: CardDef = CardDef { name: "Entry Order Thirsty", abilities: &[THIRST, THIRST], ..BEAR };

/// A land that prints it and "This land enters tapped."
static THIRSTY_TAPLAND: CardDef = CardDef { name: "Entry Order Thirsty Tapland", abilities: &[THIRST], ..TAPLAND };

/// "Target creature spell gains thirst X", from its `delayed` list.
static THIRST_GIVER: CardDef = CardDef { name: "Entry Order Thirst Giver", delayed: &[THIRST], ..RIOT_GIVER };

/// "Creatures lose all abilities" (CR 613.1f).
static SILENCER: CardDef = CardDef {
    name: "Entry Order Silencer",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[loses_all_abilities(a_creature, "Creatures lose all abilities.")],
    ..CardDef::BLANK
};

fn a_creature(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Creature)
}

fn game() -> Game {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&FILLER, &TAPLAND, &UNTAPPER, &RIOT_TAPLAND, &BEAR, &RIOT_GIVER, &COPIER, &ARTIFICER, &ARTIFACT_WATCHER, &TAKER, &THIRSTY, &THIRSTY_TAPLAND, &THIRST_GIVER, &SILENCER])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.update_player(YOU, |p| p.turn_began = 1);
    g
}

fn put(g: &mut Game, def: &'static CardDef, controller: PlayerId, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), controller, zone));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(zone, id);
    g.state.see_statics();
    id
}

/// Plays `land` from your hand and answers each order of replacement effects asked with `first` among the sources offered:
/// whether the land entered tapped, and the sources of each order asked.
fn play(g: &mut Game, land: ObjectId, first: ObjectId) -> (bool, Vec<Vec<ObjectId>>) {
    g.run();
    let r = g.pending().cloned().expect("a question");
    let option = match &r.kind {
        RequestKind::Priority { options } => options.iter().find(|o| o.source == Some(land)).cloned(),
        _ => None,
    }
    .expect("the land play is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    let mut asked = Vec::new();
    loop {
        g.run();
        let Some(r) = g.pending().cloned() else { break };
        let RequestKind::ChooseReplacement { subject, sources, hints, .. } = &r.kind else { break };
        assert_eq!(r.player, YOU, "the land's controller orders the effects (CR 616.1)");
        assert_eq!(*subject, Some(land));
        let own = sources.iter().position(|&s| s == land).expect("its own replacement is offered");
        assert_eq!(hints[own], "This land enters tapped.", "offered in its own words");
        let pick = sources.iter().position(|&s| s == first).expect("the effect to apply first");
        asked.push(sources.clone());
        g.answer(r.id, r.player, Answer::Index(pick as u8)).expect("a legal answer");
    }
    let new = g.state.obj(land).became.expect("the land entered");
    assert!(g.state.obj(new).zone.is(ZoneKind::Battlefield));
    (g.state.obj(new).tapped, asked)
}

/// Its own "enters tapped" applied first, "lands enter untapped" applies after it, and it enters untapped; the other way
/// round, its own applies last, and it enters tapped. One question, of both effects.
#[test]
fn its_own_enters_tapped_and_another_enter_untapped_apply_in_the_order_its_controller_chooses() {
    for (own_first, tapped) in [(true, false), (false, true)] {
        let mut g = game();
        let untapper = put(&mut g, &UNTAPPER, YOU, Zone::BATTLEFIELD);
        let land = put(&mut g, &TAPLAND, YOU, Zone::hand(YOU));
        let (entered_tapped, asked) = play(&mut g, land, if own_first { land } else { untapper });
        assert_eq!(entered_tapped, tapped, "its own first: {own_first}");
        assert_eq!(asked, vec![vec![land, untapper]], "asked once, of both");
    }
}

/// The effect of an opponent's permanent is ordered by the land's controller all the same (CR 616.1: the affected object's
/// controller).
#[test]
fn the_entering_permanents_controller_orders_an_opponents_effect_with_its_own() {
    let mut g = game();
    let untapper = put(&mut g, &UNTAPPER, THEM, Zone::BATTLEFIELD);
    let land = put(&mut g, &TAPLAND, YOU, Zone::hand(YOU));
    let (tapped, asked) = play(&mut g, land, untapper);
    assert!(tapped);
    assert_eq!(asked.len(), 1);
}

/// Nothing to order with: its own applies, nothing is asked. A land with none of its own meets only the other, unasked.
#[test]
fn nothing_is_asked_where_only_one_effect_applies() {
    let mut g = game();
    let land = put(&mut g, &TAPLAND, YOU, Zone::hand(YOU));
    assert_eq!(play(&mut g, land, land), (true, Vec::new()));
    let mut g = game();
    put(&mut g, &UNTAPPER, YOU, Zone::BATTLEFIELD);
    let land = put(&mut g, &FILLER, YOU, Zone::hand(YOU));
    assert_eq!(play(&mut g, land, land), (false, Vec::new()));
}

/// Riot is one of the replacements that modify how a permanent enters (CR 702.136a, 614.12), ordered with its own "enters
/// tapped" (CR 616.1): its controller is asked which applies first, and either may - riot first among them, as Rhythm of the
/// Wild's ruling on Rescuer Sphinx needs. Riot's choice is asked as riot applies: at once if it is chosen first, after the
/// other if not.
#[test]
fn riot_is_ordered_with_its_own_replacement_and_either_may_apply_first() {
    for riot_first in [true, false] {
        let mut g = game();
        let land = put(&mut g, &RIOT_TAPLAND, YOU, Zone::hand(YOU));
        g.run();
        let r = g.pending().cloned().expect("a question");
        let option = match &r.kind {
            RequestKind::Priority { options } => options.iter().find(|o| o.source == Some(land)).cloned(),
            _ => None,
        }
        .expect("the land play is offered");
        g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
        let mut asked = Vec::new();
        loop {
            g.run();
            let Some(r) = g.pending().cloned() else { break };
            match &r.kind {
                RequestKind::ChooseReplacement { sources, hints, .. } => {
                    assert_eq!(sources, &vec![land, land], "both are the land's own");
                    let riot = hints.iter().position(|h| h.starts_with("riot")).expect("riot is offered");
                    assert!(hints.iter().any(|hint| hint == "This land enters tapped."), "its own is offered");
                    asked.push("order");
                    let pick = if riot_first { riot } else { 1 - riot };
                    g.answer(r.id, r.player, Answer::Index(pick as u8)).expect("a legal answer");
                }
                RequestKind::ChooseModes { .. } => {
                    asked.push("riot");
                    g.answer(r.id, r.player, Answer::Modes(vec![intrinsic::RIOT_COUNTER])).expect("a legal answer");
                }
                _ => break,
            }
        }
        assert_eq!(asked, vec!["order", "riot"], "riot first: {riot_first}");
        let new = g.state.obj(land).became.expect("the land entered");
        assert!(g.state.obj(new).tapped, "its own applied too");
        assert_eq!(g.state.obj(new).counters(CounterKind::PlusOne), 1, "riot's counter");
    }
}

/// A card put onto the battlefield face down is turned face down before it enters (CR 708.3), and that permanent has no riot (CR
/// 708.2a): nothing is asked of it, and it enters with neither the counter nor haste.
#[test]
fn a_card_with_riot_put_onto_the_battlefield_face_down_enters_without_it() {
    let mut g = game();
    let land = put(&mut g, &RIOT_TAPLAND, YOU, Zone::hand(YOU));
    let mut c = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let new = crate::ops::put_onto_battlefield_face_down(&mut c, land, YOU, FaceDown::Manifested, false).expect("nothing is asked").expect("it entered");
    assert!(!c.chars(new).has(Keyword::Haste));
    let obj = c.s().obj(new);
    assert_eq!((obj.face_down, obj.tapped, obj.counters(CounterKind::PlusOne)), (true, false, 0));
}

/// Casts `card` from your hand, on `target` or else on whatever it may target, and confirms paying its cost of nothing: the
/// spell.
fn cast_free(g: &mut Game, card: ObjectId, target: Option<ObjectId>) -> ObjectId {
    g.run();
    let r = g.pending().cloned().expect("a question");
    let option = match &r.kind {
        RequestKind::Priority { options } => options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).cloned(),
        _ => None,
    }
    .expect("its cast is offered");
    let targets = target.map_or_else(|| option.target_candidates.clone(), |t| vec![Target::Object(t)]);
    g.answer(r.id, r.player, Answer::Act(Action { targets, ..Action::of(&option) })).expect("a legal answer");
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let RequestKind::PayCosts { options, .. } = &r.kind else { break };
        let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("it costs nothing").clone();
        g.answer(r.id, r.player, Answer::Act(Action::of(&pay))).expect("a legal answer");
    }
    let spell = g.state.obj(card).became.expect("it was cast");
    assert!(g.state.stack.iter().any(|i| i.object == spell), "it is a spell on the stack");
    spell
}

/// Passes priority until `spell` has become a permanent, answering each other question with `answer` (and failing on one it
/// does not answer): how many it answered.
fn resolve_until(g: &mut Game, spell: ObjectId, answer: impl Fn(&Request) -> Option<Answer>) -> usize {
    let mut asked = 0;
    for _ in 0..40 {
        g.run();
        // A copy of a permanent spell becomes its token before the token's entry is worked out (`ops::token_entries`),
        // which may still ask: resolved once the token is there.
        if g.state.obj(spell).became.is_some_and(|new| !g.state.obj(new).zone.is(ZoneKind::Gone)) {
            return asked;
        }
        let r = g.pending().cloned().expect("a question");
        let reply = match &r.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            other => {
                asked += 1;
                answer(&r).unwrap_or_else(|| panic!("unexpected question {other:?}"))
            }
        };
        g.answer(r.id, r.player, reply).expect("a legal answer");
    }
    panic!("it never resolved");
}

/// A creature spell that gained riot on the stack, from a resolved effect (Domri, Chaos Bringer's "it gains riot"), is a
/// permanent with riot (CR 400.7a), judged so as it enters (CR 614.12: "continuous effects that already exist and would
/// apply to the permanent"): riot applies, and its controller chooses its counter or haste (CR 702.136a) - with nothing
/// else about that has or grants riot. Chosen haste, it has haste there; the effect carried, it has riot. The Bear is cast,
/// and the Riot Giver on it, holding priority; the Giver resolves, then the Bear.
#[test]
fn a_creature_spell_that_gained_riot_on_the_stack_enters_with_riots_choice() {
    let mut g = game();
    let bear = put(&mut g, &BEAR, YOU, Zone::hand(YOU));
    let giver = put(&mut g, &RIOT_GIVER, YOU, Zone::hand(YOU));
    let spell = cast_free(&mut g, bear, None);
    cast_free(&mut g, giver, None);
    let asked = resolve_until(&mut g, spell, |r| match &r.kind {
        RequestKind::ChooseModes { source, .. } => {
            assert_eq!((*source, r.player), (spell, YOU), "riot's choice, the Bear's controller's");
            Some(Answer::Modes(vec![intrinsic::RIOT_HASTE]))
        }
        _ => None,
    });
    assert_eq!(asked, 1, "riot's choice is asked once");
    let new = g.state.obj(spell).became.expect("the Bear entered");
    assert!(g.state.obj(new).zone.is(ZoneKind::Battlefield));
    assert_eq!(g.state.obj(new).counters(CounterKind::PlusOne), 0, "haste was chosen");
    let c = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let chars = c.chars(new);
    assert!(chars.has(Keyword::Haste), "it gained haste by riot");
    assert_eq!(chars.riot, 1, "the effect carried: it has riot");
}

/// A copy of a permanent spell becomes a token as it resolves (CR 608.3f, 707.10f), "the permanent that spell becomes": what
/// resolved effects did to the copy on the stack goes on applying to the token (CR 400.7a) and it is judged with that as it
/// enters (CR 614.12), as a card's spell is. The Bear is cast and copied, and the copy - not the Bear - gains riot (a copy
/// of a spell copies no effect on the original, CR 707.2): the token asks riot's choice once, and has riot and the haste
/// chosen, the riot effect carried to it once; the Bear, after, asks nothing.
#[test]
fn the_token_a_copy_of_a_creature_spell_becomes_enters_with_the_riot_the_copy_gained() {
    let mut g = game();
    let bear = put(&mut g, &BEAR, YOU, Zone::hand(YOU));
    let copier = put(&mut g, &COPIER, YOU, Zone::hand(YOU));
    let giver = put(&mut g, &RIOT_GIVER, YOU, Zone::hand(YOU));
    let spell = cast_free(&mut g, bear, None);
    cast_free(&mut g, copier, Some(spell));
    // Passed until the Copier has resolved and you have priority with the copy on the stack.
    let copy = (0..20)
        .find_map(|_| {
            g.run();
            let r = g.pending().cloned().expect("a question");
            let copy = g.state.stack.iter().map(|i| i.object).find(|&o| g.state.obj(o).card_copy);
            if let (Some(copy), RequestKind::Priority { .. }, YOU) = (copy, &r.kind, r.player) {
                return Some(copy);
            }
            g.answer(r.id, r.player, Answer::Pass).expect("a legal answer");
            None
        })
        .expect("the Bear is copied");
    cast_free(&mut g, giver, Some(copy));
    let asked_for = std::cell::Cell::new(None);
    let asked = resolve_until(&mut g, copy, |r| match &r.kind {
        RequestKind::ChooseModes { source, .. } => {
            assert_eq!(r.player, YOU, "riot's choice, the copy's controller's");
            asked_for.set(Some(*source));
            Some(Answer::Modes(vec![intrinsic::RIOT_HASTE]))
        }
        _ => None,
    });
    assert_eq!(asked, 1, "riot's choice is asked once, as the copy resolves");
    let token = g.state.obj(copy).became.expect("the copy became a token");
    assert_eq!(asked_for.get(), Some(token), "asked for the token it becomes");
    assert!(g.state.obj(token).token && g.state.obj(token).zone.is(ZoneKind::Battlefield));
    assert_eq!(g.state.obj(token).counters(CounterKind::PlusOne), 0, "haste was chosen");
    let gains_riot = |e: &cantrip_state::ContinuousEffect| matches!(e.kind, EffectKind::AddAbility(a) if a.card == g.cards.id_of(&RIOT_GIVER));
    assert_eq!(g.state.effects.iter().filter(|e| e.affected == token && gains_riot(e)).count(), 1, "the riot effect is carried once");
    assert!(!g.state.effects.iter().any(|e| e.affected == copy && gains_riot(e)), "and is the copy's no more");
    {
        let c = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let chars = c.chars(token);
        assert!(chars.has(Keyword::Haste), "it gained haste by riot");
        assert_eq!(chars.riot, 1, "it has the riot the copy gained");
    }
    assert_eq!(resolve_until(&mut g, spell, |_| None), 0, "the Bear gained nothing, and asks nothing");
}

/// What a resolved effect made of a permanent spell on the stack is the permanent's from the instant it is one (CR 400.7a):
/// the event of its entering is seen with it (CR 603.6a). A Bear spell made an artifact on the stack enters an artifact
/// creature, and another permanent's "Whenever an artifact enters, you gain 1 life" triggers for it.
#[test]
fn another_permanents_enters_trigger_sees_what_the_spell_became_on_the_stack() {
    let mut g = game();
    put(&mut g, &ARTIFACT_WATCHER, YOU, Zone::BATTLEFIELD);
    let bear = put(&mut g, &BEAR, YOU, Zone::hand(YOU));
    let artificer = put(&mut g, &ARTIFICER, YOU, Zone::hand(YOU));
    let spell = cast_free(&mut g, bear, None);
    cast_free(&mut g, artificer, Some(spell));
    let life = g.state.player(YOU).life;
    assert_eq!(resolve_until(&mut g, spell, |_| None), 0);
    // Passed until the trigger, if any, has resolved.
    for _ in 0..20 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        if g.state.stack.is_empty() && g.state.triggers.is_empty() && r.player == YOU {
            break;
        }
        g.answer(r.id, r.player, Answer::Pass).expect("a legal answer");
    }
    let new = g.state.obj(spell).became.expect("the Bear entered");
    let c = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    assert!(c.chars(new).is(CardType::Artifact), "an artifact creature");
    assert_eq!(c.s().player(YOU).life, life + 1, "the watcher saw an artifact enter");
}

/// Only the permanent a spell becomes as it resolves keeps what resolved effects did to the spell (CR 400.7a, 608.3): a spell
/// another effect puts onto the battlefield from the stack is a new object with none of it (CR 400.7; Desertion's ruling,
/// "it was put onto the battlefield by the effect of Desertion instead"). Your Bear spell gains riot and becomes an artifact
/// on the stack; their Taker puts it onto the battlefield under their control: it enters a plain Bear, asking no riot
/// choice, with no riot and no artifact type, and your "Whenever an artifact enters" does not trigger.
#[test]
fn a_spell_an_effect_puts_onto_the_battlefield_keeps_nothing_resolved_effects_did_to_it() {
    let mut g = game();
    put(&mut g, &ARTIFACT_WATCHER, YOU, Zone::BATTLEFIELD);
    let bear = put(&mut g, &BEAR, YOU, Zone::hand(YOU));
    let giver = put(&mut g, &RIOT_GIVER, YOU, Zone::hand(YOU));
    let artificer = put(&mut g, &ARTIFICER, YOU, Zone::hand(YOU));
    let taker = put(&mut g, &TAKER, THEM, Zone::hand(THEM));
    let spell = cast_free(&mut g, bear, None);
    cast_free(&mut g, giver, Some(spell));
    cast_free(&mut g, artificer, Some(spell));
    // Passed until the Giver and the Artificer have resolved and they have priority over the Bear.
    for _ in 0..20 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        if g.state.stack.len() == 1 && r.player == THEM && matches!(r.kind, RequestKind::Priority { .. }) {
            break;
        }
        g.answer(r.id, r.player, Answer::Pass).expect("a legal answer");
    }
    assert_eq!(g.state.stack.len(), 1, "the Bear alone is left on the stack");
    cast_free(&mut g, taker, Some(spell));
    let life = g.state.player(YOU).life;
    for _ in 0..20 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        if g.state.stack.is_empty() && g.state.triggers.is_empty() && r.player == YOU {
            break;
        }
        let RequestKind::Priority { .. } = r.kind else { panic!("unexpected question {:?}", r.kind) };
        g.answer(r.id, r.player, Answer::Pass).expect("a legal answer");
    }
    let new = g.state.obj(spell).became.expect("the Bear was put onto the battlefield");
    assert!(g.state.obj(new).zone.is(ZoneKind::Battlefield));
    assert_eq!(g.state.obj(new).controller, THEM);
    assert_eq!(g.state.obj(new).counters(CounterKind::PlusOne), 0);
    assert!(!g.state.effects.iter().any(|e| e.affected == new), "no effect of the spell's is on it");
    let c = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let chars = c.chars(new);
    assert!(!chars.is(CardType::Artifact) && chars.riot == 0 && !chars.has(Keyword::Haste), "judged and arrived as its card");
    assert_eq!(c.s().player(YOU).life, life, "no artifact entered");
}

/// "As this creature enters, an opponent of your choice gains control of it" written as `CardDef::enters`: a replacement that
/// changes under whose control it enters, which is chosen before the others (CR 616.1b), not ordered as one any of which may
/// be chosen.
fn given_away(_: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.controller = THEM;
    Ok(())
}

/// "This land enters under the control of an opponent of your choice" (`CardDef::enters_under`, CR 616.1b): applied before the
/// others, so it is under that player's control as its own "enters tapped" and another's "enter untapped" are ordered, and that
/// player orders them (CR 616.1, 616.1f).
#[test]
fn a_permanent_given_to_an_opponent_as_it_enters_has_that_player_order_the_rest() {
    static HANDED_OVER: CardDef = CardDef { name: "Entry Order Handed Over", enters_under: Some(given_away), ..TAPLAND };
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &UNTAPPER, &HANDED_OVER])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&FILLER); 20]; 2], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.update_player(YOU, |p| p.turn_began = 1);
    let untapper = put(&mut g, &UNTAPPER, YOU, Zone::BATTLEFIELD);
    let land = put(&mut g, &HANDED_OVER, YOU, Zone::hand(YOU));
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("priority") };
    let option = options.iter().find(|o| o.source == Some(land)).cloned().expect("the land play is offered");
    g.answer(r.id, YOU, Answer::Act(Action::of(&option))).expect("a legal answer");
    g.run();
    let r = g.pending().cloned().expect("the order is asked");
    let RequestKind::ChooseReplacement { sources, .. } = &r.kind else { panic!("the order of replacements: {:?}", r.kind) };
    assert_eq!(r.player, THEM, "its controller as it enters orders the effects");
    let last = sources.iter().position(|&s| s == untapper).expect("the other effect is offered");
    g.answer(r.id, THEM, Answer::Index(last as u8)).expect("a legal answer");
    g.run();
    let new = g.state.obj(g.state.obj(land).became.expect("the land entered"));
    assert_eq!((new.controller, new.owner, new.tapped), (THEM, YOU, true));
}

/// "... enters transformed" written as `CardDef::enters` (CR 616.1d).
fn turned_over(_: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.transformed = true;
    Ok(())
}

static GIVEN_AWAY: CardDef = CardDef { name: "Entry Order Given Away", enters: Some(given_away), ..TAPLAND };
static TURNED_OVER: CardDef = CardDef { name: "Entry Order Turned Over", enters: Some(turned_over), ..TAPLAND };

/// An own `enters` that changes control (CR 616.1b), the face up (616.1d) or makes it a copy (616.1c) is out of its tier:
/// `enters_tier_fault` says so, and a verifying run (CANTRIP_VERIFY) stops on it as it applies; one that taps it does not.
#[test]
fn an_own_enters_out_of_its_tier_stops_a_verifying_run() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &TAPLAND, &GIVEN_AWAY, &TURNED_OVER])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&FILLER); 5]; 2], ..Default::default() });
    for (def, out_of_tier) in [(&TAPLAND, false), (&GIVEN_AWAY, true), (&TURNED_OVER, true)] {
        let id = put(&mut g, def, YOU, Zone::hand(YOU));
        let before = Entering { own: Some(table.id_of(def)), ..Entering::new(id, YOU) };
        let mut after = before;
        let mut c = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::ops::apply_own_entering(&mut c, &mut after, YOU, false, false))).is_err();
        assert_eq!(stopped, out_of_tier && crate::layers::verifying(), "{}", def.name);
        let mut copied = before;
        copied.copy = Some(Copiable::of(table.id_of(&FILLER)));
        assert!(crate::ops::enters_tier_fault(&before, &copied).is_some(), "a copy is out of its tier");
        let mut swapped = copied;
        swapped.copy = Some(Copiable::of(table.id_of(&TAPLAND)));
        assert!(crate::ops::enters_tier_fault(&copied, &swapped).is_some(), "one copy swapped for another is out of its tier");
        assert!(crate::ops::enters_tier_fault(&copied, &copied).is_none(), "a copy kept is no fault");
        if !stopped {
            assert_eq!(crate::ops::enters_tier_fault(&before, &after).is_some(), out_of_tier, "{}", def.name);
        }
    }
}

/// A copy replacement that makes it a copy of the first permanent there and doesn't say so (`Entering::enter_as_copy_of`).
fn an_untold_copy(g: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    let first = g.state().battlefield()[0];
    entering.copy = Some(g.copiable_values(first));
    Ok(())
}

static UNTOLD: CardDef = CardDef { name: "Entry Order Untold Copy", enters_as_copy: Some(an_untold_copy), ..TAPLAND };

/// The engine drops an earlier copy effect's additional effects for a later one's (CR 707.9e, 707.9g), so it has to be told of
/// each: a `CardDef::enters_as_copy` that makes a copy without `Entering::enter_as_copy_of` stops a verifying run.
#[test]
fn a_copy_replacement_that_does_not_say_it_made_a_copy_stops_a_verifying_run() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &TAPLAND, &UNTOLD])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&FILLER); 5]; 2], ..Default::default() });
    put(&mut g, &TAPLAND, YOU, Zone::BATTLEFIELD);
    let id = put(&mut g, &UNTOLD, YOU, Zone::hand(YOU));
    let mut c = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let entered = std::panic::AssertUnwindSafe(|| crate::ops::put_onto_battlefield_with(&mut c, &[(id, YOU, false)], ZoneReason::Other, &[]).is_ok());
    assert_eq!(std::panic::catch_unwind(entered).is_err(), crate::layers::verifying());
}

/// The copy effects of `UNTIL_END_OF_TURN_COPIES`: a copy of the permanent `at` that place on the battlefield, "until end of turn" or not.
fn copy_in_turn(g: &mut dyn cantrip_api::Game, entering: &mut Entering, at: usize, until_end_of_turn: bool) {
    let of = g.state().battlefield()[at];
    let lasts = if until_end_of_turn { CopyLasts::EndOfTurn } else { CopyLasts::Always };
    entering.enter_as_copy_of(of, g.copiable_values(of), CopyAlso { lasts, ..CopyAlso::NONE });
}

static UNTIL_END_OF_TURN_COPIES: [CardDef; 4] = [
    CardDef { name: "Entry Order Turn Copy", enters_as_copy: Some(|g, e| { copy_in_turn(g, e, 0, true); Ok(()) }), ..CardDef::BLANK },
    CardDef { name: "Entry Order Copy Then Turn Copy", enters_as_copy: Some(|g, e| { copy_in_turn(g, e, 0, false); copy_in_turn(g, e, 1, true); Ok(()) }), ..CardDef::BLANK },
    CardDef { name: "Entry Order Two Turn Copies", enters_as_copy: Some(|g, e| { copy_in_turn(g, e, 0, true); copy_in_turn(g, e, 1, true); Ok(()) }), ..CardDef::BLANK },
    CardDef { name: "Entry Order Turn Copy Then Copy", enters_as_copy: Some(|g, e| { copy_in_turn(g, e, 0, true); copy_in_turn(g, e, 1, false); Ok(()) }), ..CardDef::BLANK },
];

/// "Become a copy of [...] until end of turn" as a permanent enters (`CopyLasts::EndOfTurn`; CR 614.1c, 611.2a): it is what
/// the last copy effect made it, and as the turn ends what it is without the copies that last for the turn: its own card, or the
/// copy that a lasting effect applied before made it. A lasting copy applied after leaves nothing to end.
#[test]
fn a_copy_until_end_of_turn_ends_as_what_the_permanent_is_without_it() {
    let [turn, copy_then_turn, two_turns, turn_then_copy] = &UNTIL_END_OF_TURN_COPIES;
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&FILLER, &TAPLAND, turn, copy_then_turn, two_turns, turn_then_copy])));
    let (first, second) = (table.id_of(&TAPLAND), table.id_of(&FILLER));
    for (def, now, ends_as) in
        [(turn, first, Some(None)), (copy_then_turn, second, Some(Some(first))), (two_turns, second, Some(None)), (turn_then_copy, second, None)]
    {
        let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&FILLER); 5]; 2], ..Default::default() });
        put(&mut g, &TAPLAND, YOU, Zone::BATTLEFIELD);
        put(&mut g, &FILLER, YOU, Zone::BATTLEFIELD);
        let id = put(&mut g, def, YOU, Zone::hand(YOU));
        let mut c = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        assert!(crate::ops::put_onto_battlefield_with(&mut c, &[(id, YOU, false)], ZoneReason::Other, &[]).is_ok());
        let entered = *g.state.battlefield().last().expect("it entered");
        assert_eq!(g.state.obj(entered).copy.map(|copy| copy.card), Some(now), "{}", def.name);
        let ends: Vec<Option<CardId>> = g
            .state
            .effects
            .iter()
            .filter(|e| e.affected == entered && e.duration == Duration::EndOfTurn)
            .filter_map(|e| match e.kind {
                EffectKind::RestoreCopy { prior: beneath, .. } => Some(beneath.map(|copy| copy.card)),
                _ => None,
            })
            .collect();
        assert_eq!(ends, Vec::from_iter(ends_as), "{}", def.name);
    }
}

/// Copies that last otherwise, each applied over the one before as a permanent enters (CR 613.7, 707.5): as one ends, by the turn or by
/// the permanent being turned face down, it is what the latest of the rest makes it, in either order and however they alternate.
#[test]
fn copies_that_end_at_different_times_each_end_alone() {
    use CopyLasts::{Always, EndOfTurn as Turn, UntilTurnedFaceDown as Down};
    static CARDS: [CardDef; 5] = [
        CardDef { name: "Entry Order Ending Copy A", ..CardDef::BLANK },
        CardDef { name: "Entry Order Ending Copy B", ..CardDef::BLANK },
        CardDef { name: "Entry Order Ending Copy C", ..CardDef::BLANK },
        CardDef { name: "Entry Order Ending Copy D", ..CardDef::BLANK },
        CardDef { name: "Entry Order Ending Copy Itself", ..CardDef::BLANK },
    ];
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new(CARDS.iter().chain([&FILLER]))));
    let [a, b, c, d, itself] = [0, 1, 2, 3, 4].map(|i| table.id_of(&CARDS[i]));
    // The copies it enters as in turn, and what it is then, without the turn's, without the face-down one's, and without either.
    let cases: [(&[(CardId, CopyLasts)], [CardId; 4]); 7] = [
        (&[(a, Down)], [a, a, itself, itself]),
        (&[(a, Down), (b, Turn)], [b, a, b, itself]),
        (&[(a, Turn), (b, Down)], [b, b, a, itself]),
        (&[(a, Down), (b, Turn), (c, Down)], [c, c, b, itself]),
        (&[(a, Turn), (b, Down), (c, Turn), (d, Down)], [d, d, c, itself]),
        (&[(a, Always), (b, Turn), (c, Down)], [c, c, b, a]),
        (&[(a, Turn), (b, Down), (c, Always)], [c, c, c, c]),
    ];
    for (copies, is) in cases {
        for down_first in [false, true] {
            let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&FILLER); 5]; 2], ..Default::default() });
            let id = put(&mut g, &CARDS[4], YOU, Zone::BATTLEFIELD);
            let mut entering = Entering::new(id, YOU);
            for &(card, lasts) in copies {
                entering.enter_as_copy_of(ObjectId::NONE, Copiable::of(card), CopyAlso { lasts, ..CopyAlso::NONE });
            }
            g.state.update_obj(id, |o| o.copy = entering.copy);
            let mut cx = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            crate::ops::entered_as_ending_copy(&mut cx, id, entering.copied.expect("it is a copy"));
            let now = |g: &Game| g.state.obj(id).copy.map_or(itself, |copy| copy.card);
            assert_eq!(now(&g), is[0], "{copies:?}");
            let (first, second) = if down_first { (Duration::UntilTurnedFaceDown, Duration::EndOfTurn) } else { (Duration::EndOfTurn, Duration::UntilTurnedFaceDown) };
            g.state.effects_retain(|e| e.duration != first);
            assert_eq!(now(&g), is[if down_first { 2 } else { 1 }], "{copies:?}");
            g.state.effects_retain(|e| e.duration != second);
            assert_eq!(now(&g), is[3], "{copies:?}");
        }
    }
}

/// The line offered for a permanent's own entering replacement: its static ability's, not reminder text's nor a triggered
/// ability's after an ability word.
#[test]
fn its_own_replacement_is_offered_in_the_line_that_says_how_it_enters() {
    let says = crate::replace::says_how_it_enters;
    assert!(says("This land enters tapped."));
    assert!(says("As this creature enters, choose a color."));
    assert!(says("If this artifact would enter, you may discard a land card instead."));
    assert!(!says("(As this Saga enters and after your draw step, add a lore counter.)"));
    assert!(!says("Landfall — Whenever a land you control enters, you gain 1 life."));
    assert!(!says("When this creature enters, draw a card."));
    assert!(!says("Flying (This creature can't be blocked except by creatures with flying or reach.)"));
}

/// "Enters with ... counters" held as an ability (`AbilityDef::EntersWith`: bloodthirst) applies once for each instance, printed or
/// gained by the spell (CR 702.54c, 400.7a), and nothing is asked: in any order they add the same. With nothing to count, none
/// applies. A permanent that already entered gets nothing for what is counted later.
#[test]
fn each_enters_with_ability_printed_or_gained_adds_its_own_counters_unasked() {
    for (lost, card, gains, counters) in
        [(0, &THIRSTY, true, 0), (2, &THIRSTY, false, 4), (2, &THIRSTY, true, 6), (3, &BEAR, true, 3), (3, &BEAR, false, 0)]
    {
        let mut g = game();
        g.state.update_player(THEM, |p| p.life = 20 - lost);
        let card = put(&mut g, card, YOU, Zone::hand(YOU));
        let giver = put(&mut g, &THIRST_GIVER, YOU, Zone::hand(YOU));
        let spell = cast_free(&mut g, card, None);
        if gains {
            cast_free(&mut g, giver, None);
        }
        assert_eq!(resolve_until(&mut g, spell, |_| None), 0, "nothing is asked");
        let new = g.state.obj(spell).became.expect("it entered");
        assert_eq!(g.state.obj(new).counters(CounterKind::PlusOne), counters, "{lost} lost, gained one: {gains}");
        g.state.update_player(THEM, |p| p.life = 10);
        g.run();
        assert_eq!(g.state.obj(new).counters(CounterKind::PlusOne), counters, "counted as it entered");
    }
}

/// A copy of the spell has the abilities its card prints (CR 707.2), and its token enters with them, not with one an effect gave
/// the original.
#[test]
fn the_token_a_copy_becomes_enters_with_the_printed_abilities_counters() {
    let mut g = game();
    g.state.update_player(THEM, |p| p.life = 19);
    let card = put(&mut g, &THIRSTY, YOU, Zone::hand(YOU));
    let giver = put(&mut g, &THIRST_GIVER, YOU, Zone::hand(YOU));
    let copier = put(&mut g, &COPIER, YOU, Zone::hand(YOU));
    let spell = cast_free(&mut g, card, None);
    cast_free(&mut g, copier, Some(spell));
    cast_free(&mut g, giver, Some(spell));
    assert_eq!(resolve_until(&mut g, spell, |_| None), 0);
    let new = g.state.obj(spell).became.expect("it entered");
    assert_eq!(g.state.obj(new).counters(CounterKind::PlusOne), 3, "its two and the one it gained");
    let token = g.state.battlefield().iter().copied().find(|&o| g.state.obj(o).token).expect("the copy is a token");
    assert_eq!(g.state.obj(token).counters(CounterKind::PlusOne), 2, "its two");
}

/// It is ordered with the others that modify how the permanent enters (CR 616.1), offered in its own words, and both apply
/// whichever is first - and not offered, so that nothing is asked, while it would give no counter.
#[test]
fn an_enters_with_ability_is_ordered_with_another_replacement_only_while_it_gives_counters() {
    for (lost, first) in [(0, 0), (2, 0), (2, 1)] {
        let mut g = game();
        g.state.update_player(THEM, |p| p.life = 20 - lost);
        let land = put(&mut g, &THIRSTY_TAPLAND, YOU, Zone::hand(YOU));
        g.run();
        let r = g.pending().cloned().expect("a question");
        let option = match &r.kind {
            RequestKind::Priority { options } => options.iter().find(|o| o.source == Some(land)).cloned(),
            _ => None,
        }
        .expect("the land play is offered");
        g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
        let mut asked = 0;
        loop {
            g.run();
            let Some(r) = g.pending().cloned() else { break };
            let RequestKind::ChooseReplacement { sources, hints, .. } = &r.kind else { break };
            assert_eq!(sources, &vec![land, land], "both are the land's own");
            assert_eq!(hints, &["This land enters tapped.", "Thirst X"]);
            asked += 1;
            g.answer(r.id, r.player, Answer::Index(first)).expect("a legal answer");
        }
        assert_eq!(asked, i32::from(lost > 0));
        let new = g.state.obj(land).became.expect("the land entered");
        assert!(g.state.obj(new).tapped);
        assert_eq!(g.state.obj(new).counters(CounterKind::PlusOne), lost);
    }
}

/// A permanent that would have no abilities there enters without them (CR 614.12): one put onto the battlefield face down (CR 708.2a),
/// and a creature entering where creatures lose all abilities (CR 613.1f). An ability its spell gained after that loss began is
/// kept, as the two apply in timestamp order (CR 613.7).
#[test]
fn a_permanent_that_would_have_lost_its_enters_with_ability_gets_no_counters() {
    let mut g = game();
    g.state.update_player(THEM, |p| p.life = 18);
    let card = put(&mut g, &THIRSTY, YOU, Zone::hand(YOU));
    let mut c = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let new = crate::ops::put_onto_battlefield_face_down(&mut c, card, YOU, FaceDown::Manifested, false).expect("nothing is asked").expect("it entered");
    assert_eq!(c.s().obj(new).counters(CounterKind::PlusOne), 0);

    for (gains, counters) in [(false, 0), (true, 2)] {
        let mut g = game();
        g.state.update_player(THEM, |p| p.life = 18);
        put(&mut g, &SILENCER, THEM, Zone::BATTLEFIELD);
        let card = put(&mut g, &THIRSTY, YOU, Zone::hand(YOU));
        let giver = put(&mut g, &THIRST_GIVER, YOU, Zone::hand(YOU));
        let spell = cast_free(&mut g, card, None);
        if gains {
            cast_free(&mut g, giver, None);
        }
        assert_eq!(resolve_until(&mut g, spell, |_| None), 0);
        let new = g.state.obj(spell).became.expect("it entered");
        assert_eq!(g.state.obj(new).counters(CounterKind::PlusOne), counters);
    }
}
