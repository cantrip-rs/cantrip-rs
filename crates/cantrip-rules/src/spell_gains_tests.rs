//! What a spell gains as it is cast it has on the stack (CR 601.2a, 610.5, 611.3d), and so has the permanent it becomes, as it
//! enters (CR 400.7a-b, 603.6a): an ability a permanent gives such spells, whatever they are cast for (`CardDef::spell_gains`),
//! one the way it is cast by gives it (`GrantedWay::gains`), and one a resolved spell or ability gives those a player casts later in
//! the turn (`CardDef::lasting_spell_gains`, CR 611.2f). One mechanism, an effect on the spell (`ops::carry_effects`),
//! which layer 6 orders with every other (CR 613.7). Over test cards: an enters trigger given so (Ashling, the Limitless's
//! evoke), and one with an optional cost to pay as the spell is cast (`paid_as_it_is_cast_for_its_permanent`: the offspring
//! Zinnia, Valley's Voice gives).

use crate::{Cx, Game, Setup, ops, resolve};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn this_enters(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if *new == source && to.is(ZoneKind::Battlefield) => Fired::PLAIN,
        _ => None,
    }
}

fn gain_one(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    Ok(())
}

const ENTERS_GAIN: AbilityDef = triggered(when(EventMask::ZONE_CHANGE, this_enters), gain_one, "When this permanent enters, you gain 1 life.");

/// "Elemental spells you cast from your hand".
fn elemental_from_your_hand(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.obj(spell).cast_from == Some(ZoneKind::Hand) && q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Elemental))
}

/// "Elemental spells you cast from your hand gain 'When this permanent enters, you gain 1 life' as you cast them."
static GIVER: CardDef = CardDef {
    name: "Spell Gains Test Giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    spell_gains: &[SpellGain { gains: elemental_from_your_hand, ability: 0 }],
    delayed: &[ENTERS_GAIN],
    ..CardDef::BLANK
};

fn for_nothing(_: &dyn Query, asker: &Asker, _: ObjectId, player: PlayerId) -> Option<Cost> {
    (player == asker.controller).then_some(Cost::NONE)
}

/// "You may cast spells from your hand [this way]. If you do, it gains 'When this permanent enters, you gain 1 life.'"
static WAY_GIVER: CardDef = CardDef {
    name: "Spell Gains Test Way Giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    granted_ways: &[GrantedWay { text: "this way", cost: for_nothing, from: ZoneKind::Hand, gains: Some(0), ..GrantedWay::CAST }],
    delayed: &[ENTERS_GAIN],
    ..CardDef::BLANK
};

/// "The next Elemental spell you cast from your hand this turn gains 'When this permanent enters, you gain 1 life.'", and the same
/// of every such spell this turn; its third gives each "When you cast this spell, you gain 1 life" instead.
static GIFT: CardDef = CardDef {
    name: "Spell Gains Test Gift",
    types: TypeSet::of(&[CardType::Instant]),
    lasting_spell_gains: &[
        LastingSpellGain { text: "the next", gain: SpellGain { gains: elemental_from_your_hand, ability: 0 }, next: true },
        LastingSpellGain { text: "each", gain: SpellGain { gains: elemental_from_your_hand, ability: 0 }, next: false },
        LastingSpellGain { text: "each, cast", gain: SpellGain { gains: elemental_from_your_hand, ability: 1 }, next: false },
    ],
    delayed: &[ENTERS_GAIN, CAST_GAIN],
    ..CardDef::BLANK
};
const NEXT: u8 = 0;
const EACH: u8 = 1;
const EACH_CAST: u8 = 2;

/// "When you cast this spell, you gain 1 life."
const CAST_GAIN: AbilityDef = triggered(when_this_spell_is_cast(cast_this), gain_one, "When you cast this spell, you gain 1 life.");

fn cast_this(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    matches!(event, Event::SpellCast { spell, .. } if *spell == source).then_some(Fired::default())
}

/// "This spell has 'When you cast this spell, you gain 1 life'", by a static ability of its own (Bloodbraid Marauder).
static SELF_GIVER: CardDef = CardDef {
    name: "Spell Gains Test Self Giver",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    statics: &[static_ability(
        Layer::Ability,
        |_, source, affected, _| source == affected,
        cantrip_mechanics::statics::grant_delayed_ability,
        "This spell has \"When you cast this spell, you gain 1 life.\"",
    )
    .own()],
    delayed: &[CAST_GAIN],
    ..CardDef::BLANK
};

static ELEMENTAL: CardDef = CardDef {
    name: "Spell Gains Test Elemental",
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Elemental]),
    power: Some(5),
    toughness: Some(4),
    text: "Morph {0}",
    ways: &[face_down_way(WayKind::Morph, Cost::NONE, "Morph {0}")],
    ..CardDef::BLANK
};

/// An Elemental creature card with an Adventure that is no Elemental.
static ADVENTURER: CardDef = CardDef { name: "Spell Gains Test Adventurer", text: "", ways: &[], adventure: Some(&ADVENTURE), ..ELEMENTAL };
static ADVENTURE: CardDef = CardDef {
    name: "Spell Gains Test Adventure",
    types: TypeSet::of(&[CardType::Sorcery]),
    subtypes: SubtypeSet::of(&[Subtype::Adventure]),
    ..CardDef::BLANK
};

static GOBLIN: CardDef = CardDef { name: "Spell Gains Test Goblin", subtypes: SubtypeSet::of(&[Subtype::Goblin]), text: "", ways: &[], ..ELEMENTAL };

fn creatures(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature)
}

/// "Creatures lose all abilities." (Dress Down, Humility)
static STRIPPER: CardDef = CardDef {
    name: "Spell Gains Test Stripper",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[loses_all_abilities(creatures, "Creatures lose all abilities.")],
    ..CardDef::BLANK
};

/// "Creature spells you cast with no abilities among their rules text's cost {1} more" - what reads the spell as it would be.
fn no_abilities_cost_more(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if q.chars(spell).ability_count() == 0 => CostDelta { more: mana("{1}"), ..CostDelta::NONE },
        _ => CostDelta::NONE,
    }
}
static TAX: CardDef =
    CardDef { name: "Spell Gains Test Tax", types: TypeSet::of(&[CardType::Artifact]), cost_changes: &[no_abilities_cost_more], ..CardDef::BLANK };

fn creature_enters(q: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Battlefield) && q.chars(z.object).is(CardType::Creature))
}
fn exile_it(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.to = Zone::exile(YOU);
    }
}
/// "If a creature would enter, exile it instead."
static WARDEN: CardDef = CardDef {
    name: "Spell Gains Test Warden",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::ZoneChange, creature_enters, exile_it, "exile it instead")],
    ..CardDef::BLANK
};

/// "The next spell you cast this turn has improvise", and the same of convoke, delve and assist (CR 702.126a, 702.51a, 702.66a,
/// 702.132a).
static PAYER: CardDef = CardDef {
    name: "Spell Gains Test Payer",
    types: TypeSet::of(&[CardType::Instant]),
    lasting_spell_gains: &[
        LastingSpellGain { text: "improvise", gain: SpellGain { gains: |_, _, _, _| true, ability: 0 }, next: true },
        LastingSpellGain { text: "convoke", gain: SpellGain { gains: |_, _, _, _| true, ability: 1 }, next: true },
        LastingSpellGain { text: "delve", gain: SpellGain { gains: |_, _, _, _| true, ability: 2 }, next: true },
        LastingSpellGain { text: "assist", gain: SpellGain { gains: |_, _, _, _| true, ability: 3 }, next: true },
    ],
    delayed: &[
        given_pay_with(PayWith { improvise: true, ..PayWith::NONE }, "Improvise"),
        given_pay_with(PayWith { convoke: true, ..PayWith::NONE }, "Convoke"),
        given_pay_with(PayWith { delve: true, ..PayWith::NONE }, "Delve"),
        given_pay_with(PayWith { assist: true, ..PayWith::NONE }, "Assist"),
    ],
    ..CardDef::BLANK
};
const IMPROVISE: u8 = 0;

/// A {2} creature spell, and an artifact creature that taps for nothing.
static COSTLY: CardDef = CardDef { name: "Spell Gains Test Costly", cost: mana("{2}"), has_cost: true, text: "", ways: &[], ..ELEMENTAL };
static RELIC: CardDef = CardDef { name: "Spell Gains Test Relic", types: TypeSet::of(&[CardType::Artifact, CardType::Creature]), text: "", ways: &[], ..ELEMENTAL };

/// "Creature spells you cast gain 'You may pay an additional {1} as you cast this spell. If you do, when it enters, you gain 1
/// life' as you cast them" (the shape of offspring, CR 702.175a).
static OFFERER: CardDef = CardDef {
    name: "Spell Gains Test Offerer",
    types: TypeSet::of(&[CardType::Enchantment]),
    spell_gains: &[SpellGain { gains: |q, _, spell, _| q.chars(spell).is(CardType::Creature), ability: 0 }],
    labels: &["Without it", "Pay {1}"],
    delayed: &[paid_as_it_is_cast_for_its_permanent(
        OptionalCost::new(Cost::mana(mana("{1}"))),
        when(EventMask::ZONE_CHANGE, this_enters),
        gain_one,
        "When this permanent enters, if you paid its additional cost, you gain 1 life.",
    )],
    ..CardDef::BLANK
};

/// A creature with an ability of its own that offers an additional {1} and triggers as it is cast, for 10 life (the shape of
/// casualty, CR 702.153a).
static CASTER: CardDef = CardDef {
    name: "Spell Gains Test Caster",
    labels: &["Without it", "Pay {1}"],
    abilities: &[paid_as_it_is_cast(OptionalCost::new(Cost::mana(mana("{1}"))), gain_ten, "When you cast this spell, if you paid, you gain 10 life.")],
    text: "",
    ways: &[],
    ..ELEMENTAL
};
fn gain_ten(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 10);
    Ok(())
}

static FILLER: CardDef = CardDef { name: "Spell Gains Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn game() -> Game {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&FILLER, &GIVER, &WAY_GIVER, &GIFT, &SELF_GIVER, &ELEMENTAL, &ADVENTURER, &ADVENTURE, &GOBLIN, &STRIPPER, &TAX, &WARDEN, &PAYER, &COSTLY, &RELIC, &OFFERER, &CASTER])));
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

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(g: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, zone));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(zone, id);
    g.state.see_statics();
    id
}

/// Does `it` to the game while a player has priority, who is then asked afresh: an answer goes back to the state the question
/// was asked in, so a change made behind the question would be lost.
fn meanwhile<T>(g: &mut Game, it: impl FnOnce(&mut Cx) -> T) -> T {
    let done = it(&mut cx(g));
    let at = g.state.agenda.len() - 1;
    assert!(matches!(g.state.agenda[at].pending.as_ref().map(|r| &r.kind), Some(RequestKind::Priority { .. })), "a player has priority");
    g.state.update_frame(at, |f| f.pending = None);
    done
}

/// The casts of `card` offered now, if any.
fn casts(g: &mut Game, card: ObjectId) -> Vec<ActionOption> {
    g.run();
    match &g.pending().expect("a question").kind {
        RequestKind::Priority { options } => options.iter().filter(|o| crate::actions::looks(g, YOU, o) && o.kind == ActionKind::CastSpell && o.source == Some(card)).cloned().collect(),
        other => panic!("not priority: {other:?}"),
    }
}

/// Casts `card` by the offered cast `pick` accepts, paying with what is in the pool: the spell.
fn cast(g: &mut Game, card: ObjectId, pick: impl Fn(&ActionOption) -> bool) -> ObjectId {
    let option = casts(g, card).into_iter().find(pick).expect("the cast is offered");
    let r = g.pending().cloned().expect("priority");
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let RequestKind::PayCosts { options, .. } = &r.kind else { break };
        let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("the pool pays").clone();
        g.answer(r.id, r.player, Answer::Act(Action::of(&pay))).expect("a legal answer");
    }
    g.state.obj(card).became.expect("it was cast")
}

fn plain(o: &ActionOption) -> bool {
    o.index == 0 && o.granted_by.is_none()
}

/// Passes priority until nothing is on the stack and nothing waits to be put there, putting triggers on it in the order asked in.
fn settle(g: &mut Game) {
    for _ in 0..40 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        if let RequestKind::OrderTriggers { sources, .. } = &r.kind {
            g.answer(r.id, r.player, Answer::Order((0..sources.len() as u32).collect())).expect("an order");
            continue;
        }
        if g.state.stack.is_empty() && g.state.triggers.is_empty() {
            return;
        }
        assert!(matches!(r.kind, RequestKind::Priority { .. }), "unexpected question {:?}", r.kind);
        g.answer(r.id, r.player, Answer::Pass).expect("a legal answer");
    }
    panic!("the stack never emptied");
}

fn has_it(g: &Game, id: ObjectId) -> bool {
    crate::layers::chars(g.cards, &g.state, &g.log, id).abilities().any(|a| a.is_delayed())
}

fn life(g: &Game) -> i32 {
    g.state.player(YOU).life
}

/// The spell has the ability on the stack, and the permanent has it as it enters, so its enters trigger triggers (CR 603.6a),
/// once - whether what gave it is still there or has left (CR 400.7a-b; Ashling's ruling of 2025-11-17). Given to the spell,
/// or by the way it is cast by.
#[test]
fn the_permanent_has_what_its_spell_gained_as_it_enters_even_once_the_giver_has_left() {
    for (giver, by_way) in [(&GIVER, false), (&WAY_GIVER, true)] {
        for leaves in [false, true] {
            let mut g = game();
            let source = put(&mut g, giver, Zone::BATTLEFIELD);
            let card = put(&mut g, &ELEMENTAL, Zone::hand(YOU));
            let spell = cast(&mut g, card, |o| o.index == 0 && o.granted_by.is_some() == by_way);
            assert!(has_it(&g, spell), "the spell has it on the stack");
            if leaves {
                meanwhile(&mut g, |cx| ops::move_to(cx, source, Zone::graveyard(YOU)));
            }
            let before = life(&g);
            settle(&mut g);
            assert_eq!(g.state.obj(source).zone.is(ZoneKind::Battlefield) && g.state.obj(source).became.is_none(), !leaves);
            let permanent = g.state.obj(spell).became.expect("it entered");
            assert!(has_it(&g, permanent), "by its way {by_way}, the giver gone {leaves}");
            assert_eq!(life(&g), before + 1, "it triggers as it enters: by its way {by_way}, the giver gone {leaves}");
        }
    }
}

/// A way's "if you do" gives nothing to a spell cast without it; "[such] spells you cast gain" is whatever it is cast for, but
/// only such spells: an Elemental cast from a hand, not a Goblin, nor an Elemental cast face down (CR 708.2), which has no
/// creature type, nor does turning it up make it one that was.
#[test]
fn only_the_spells_the_text_names_gain_it() {
    let gained = |giver, card: &'static CardDef, face_down: bool| {
        let mut g = game();
        put(&mut g, giver, Zone::BATTLEFIELD);
        g.state.add_mana(YOU, Mana::C, 3, ObjectId::NONE, None, ManaLasts::Step, false);
        let card = put(&mut g, card, Zone::hand(YOU));
        let spell = cast(&mut g, card, |o| o.granted_by.is_none() && (o.index != 0) == face_down);
        let on_the_stack = has_it(&g, spell);
        let before = life(&g);
        settle(&mut g);
        let permanent = g.state.obj(spell).became.expect("it entered");
        assert_eq!(g.state.obj(permanent).face_down, face_down);
        assert_eq!((has_it(&g, permanent), life(&g) - before), (on_the_stack, i32::from(on_the_stack)));
        on_the_stack
    };
    assert!(gained(&GIVER, &ELEMENTAL, false));
    assert!(!gained(&GIVER, &ELEMENTAL, true), "a face-down spell is no Elemental");
    assert!(!gained(&GIVER, &GOBLIN, false));
    assert!(!gained(&WAY_GIVER, &ELEMENTAL, false), "cast for its mana cost, not the way that gives it");
    // Cast as its Adventure, an Elemental creature card is no Elemental spell (CR 716.3b).
    for (way, gains) in [(0, true), (WAY_ADVENTURE, false)] {
        let mut g = game();
        put(&mut g, &GIVER, Zone::BATTLEFIELD);
        let card = put(&mut g, &ADVENTURER, Zone::hand(YOU));
        let spell = cast(&mut g, card, |o| o.index == way);
        assert_eq!(has_it(&g, spell), gains, "cast by its way {way}");
    }
}

/// "Creatures lose all abilities" takes what the spell gained if it is the newer (CR 613.7), though the permanent enters later
/// still - and then it has no enters trigger to trigger (CR 603.6a). What a static ability's "[such] spells you cast gain" gives
/// is a one-shot effect's (CR 610.5), as old as the cast: only a loss that came while the spell was on the stack takes it. What
/// a way gives is a continuous effect from the static ability that gives the way (CR 611.3d), as old as the object with that
/// ability (CR 613.7a): one that came between it and the cast takes it too.
#[test]
fn a_loss_of_all_abilities_takes_what_the_spell_gained_if_it_is_newer() {
    for (giver, by_way) in [(&GIVER, false), (&WAY_GIVER, true)] {
        for (loss, kept) in [("before the giver", true), ("before the cast", !by_way), ("in response", false)] {
            let mut g = game();
            let lose = |g: &mut Game, now| {
                if loss == now {
                    put(g, &STRIPPER, Zone::BATTLEFIELD);
                }
            };
            lose(&mut g, "before the giver");
            put(&mut g, giver, Zone::BATTLEFIELD);
            lose(&mut g, "before the cast");
            let card = put(&mut g, &ELEMENTAL, Zone::hand(YOU));
            let spell = cast(&mut g, card, |o| o.index == 0 && o.granted_by.is_some() == by_way);
            meanwhile(&mut g, |cx| lose(cx.g, "in response"));
            let before = life(&g);
            settle(&mut g);
            let permanent = g.state.obj(spell).became.expect("it entered");
            assert_eq!((has_it(&g, permanent), life(&g) - before), (kept, i32::from(kept)), "by its way {by_way}, the loss {loss}");
        }
    }
}

/// A continuous effect from a static ability has the timestamp of the object the ability is on (CR 613.7a), so what a way gave
/// gets the new one its giver gets (CR 613.7d-g), and is newer than a loss that came in between. A one-shot effect's (CR 610.5)
/// is the spell's alone.
#[test]
fn what_a_way_gave_has_its_givers_new_timestamp() {
    for (giver, by_way) in [(&GIVER, false), (&WAY_GIVER, true)] {
        let mut g = game();
        let source = put(&mut g, giver, Zone::BATTLEFIELD);
        let card = put(&mut g, &ELEMENTAL, Zone::hand(YOU));
        let spell = cast(&mut g, card, |o| o.index == 0 && o.granted_by.is_some() == by_way);
        settle(&mut g);
        let permanent = g.state.obj(spell).became.expect("it entered");
        meanwhile(&mut g, |cx| put(cx.g, &STRIPPER, Zone::BATTLEFIELD));
        assert!(!has_it(&g, permanent));
        let mark = g.state.mark();
        g.state.give_new_timestamp(source);
        assert_eq!(has_it(&g, permanent), by_way);
        g.state.revert(mark);
        assert!(!has_it(&g, permanent));
    }
}

/// Two spells cast by one permanent's way have what it gave them from one ability, at one timestamp (CR 613.7a), and are two
/// effects: the second, a mutating spell, merged with the first's permanent (CR 702.140c, 702.140f), it has the ability twice.
#[test]
fn two_gifts_of_one_giver_on_one_permanent_are_two() {
    let mut g = game();
    put(&mut g, &WAY_GIVER, Zone::BATTLEFIELD);
    let cards = [(); 2].map(|()| put(&mut g, &ELEMENTAL, Zone::hand(YOU)));
    let spells = cards.map(|card| {
        let spell = cast(&mut g, card, |o| o.index == 0 && o.granted_by.is_some());
        settle(&mut g);
        g.state.obj(spell).became.expect("it entered")
    });
    meanwhile(&mut g, |cx| ops::carry_effects(cx, spells[1], spells[0]));
    let count = |id| crate::layers::chars(g.cards, &g.state, &g.log, id).abilities().filter(|a| a.is_delayed()).count();
    assert_eq!((count(spells[0]), count(spells[1])), (2, 0));
}

/// What a spell gained is no copiable value (CR 707.2), so a copy of it has not, nor has the token the copy becomes (CR 707.10f).
#[test]
fn a_copy_of_the_spell_has_not_what_it_gained() {
    let mut g = game();
    put(&mut g, &GIVER, Zone::BATTLEFIELD);
    let card = put(&mut g, &ELEMENTAL, Zone::hand(YOU));
    let spell = cast(&mut g, card, plain);
    let copy = meanwhile(&mut g, |cx| ops::copy_spell(cx, spell, YOU, false)).ok().flatten().expect("the spell is copied");
    assert!(has_it(&g, spell) && !has_it(&g, copy));
    let before = life(&g);
    settle(&mut g);
    let (permanent, token) = (g.state.obj(spell).became.unwrap(), g.state.obj(copy).became.unwrap());
    assert!(g.state.obj(token).token && has_it(&g, permanent) && !has_it(&g, token));
    assert_eq!(life(&g), before + 1, "the card's permanent triggers, the token does not");
}

/// The card the spell was, put anywhere but onto the battlefield as the permanent it becomes, is a new object without it (CR
/// 400.7): countered, returned to a hand, or exiled instead of entering (CR 614.6).
#[test]
fn the_card_a_spell_that_never_entered_becomes_has_nothing_of_it() {
    for (case, zone) in [("countered", Zone::graveyard(YOU)), ("returned", Zone::hand(YOU)), ("exiled instead", Zone::exile(YOU))] {
        let mut g = game();
        put(&mut g, &GIVER, Zone::BATTLEFIELD);
        let card = put(&mut g, &ELEMENTAL, Zone::hand(YOU));
        let spell = cast(&mut g, card, plain);
        let before = life(&g);
        match case {
            "countered" => meanwhile(&mut g, |cx| resolve::counter(cx, spell)),
            "returned" => meanwhile(&mut g, |cx| resolve::remove_spell(cx, spell, CounterTo::Hand)),
            _ => {
                meanwhile(&mut g, |cx| put(cx.g, &WARDEN, Zone::BATTLEFIELD));
            }
        }
        settle(&mut g);
        let now = g.state.obj(spell).became.expect("it left the stack");
        assert_eq!(g.state.obj(now).zone, zone, "{case}");
        assert!(!has_it(&g, now) && life(&g) == before, "{case}");
        assert!(!g.state.effects.iter().any(|e| e.affected == spell), "{case}: an effect on an object that is gone is dropped");
    }
}

/// The text that gives the ability is read as it is when the spell is cast (CR 612.1, 612.2), and the ability keeps its words:
/// with "Elemental" changed to "Goblin", a Goblin gains it and an Elemental does not.
#[test]
fn the_giver_gives_it_in_the_words_of_its_text_as_the_spell_is_cast() {
    let mut g = game();
    let giver = put(&mut g, &GIVER, Zone::BATTLEFIELD);
    let change = EffectKind::ChangeText { from: Word::Subtype(Subtype::Elemental), to: Word::Subtype(Subtype::Goblin) };
    cantrip_api::Game::add_effect(&mut cx(&mut g), giver, giver, change, Duration::Indefinite);
    let elemental = put(&mut g, &ELEMENTAL, Zone::hand(YOU));
    let goblin = put(&mut g, &GOBLIN, Zone::hand(YOU));
    let spell = cast(&mut g, elemental, plain);
    assert!(!has_it(&g, spell));
    settle(&mut g);
    let spell = cast(&mut g, goblin, plain);
    let gained = g.state.effects.iter().find(|e| e.affected == spell).expect("the Goblin gains it");
    assert_eq!(gained.words.subtype(Subtype::Elemental), Subtype::Goblin);
}

/// `player`'s resolved GIFT, in its graveyard, made its `index`th effect, for the spells `player` casts.
fn give(g: &mut Game, index: u8, player: PlayerId, words: Words) {
    let gift = put(g, &GIFT, Zone::graveyard(player));
    let kind = EffectKind::SpellGain { card: g.cards.id_of(&GIFT), index, player, words };
    cantrip_api::Game::add_player_effect(&mut cx(g), player, gift, kind, Duration::EndOfTurn);
}

/// The same of PAYER.
fn give_to_pay(g: &mut Game, index: u8) {
    let source = put(g, &PAYER, Zone::graveyard(YOU));
    let kind = EffectKind::SpellGain { card: g.cards.id_of(&PAYER), index, player: YOU, words: Words::NONE };
    cantrip_api::Game::add_player_effect(&mut cx(g), YOU, source, kind, Duration::EndOfTurn);
}

/// What may pay for `card`, in hand or on the stack, besides mana.
fn paid_with(g: &mut Game, card: ObjectId) -> PayWith {
    crate::cast::payable::pay_with(&cx(g), &[], YOU, card, &COSTLY, None)
}

fn lasting_gains(g: &Game) -> usize {
    g.state.effects.iter().filter(|e| matches!(e.kind, EffectKind::SpellGain { .. })).count()
}

/// How many times the object has the ability.
fn times(g: &Game, id: ObjectId) -> usize {
    crate::layers::chars(g.cards, &g.state, &g.log, id).abilities().filter(|a| a.is_delayed()).count()
}

/// "The next [such] spell you cast this turn" (CR 611.2f): a spell of another kind neither gains the ability nor uses the effect
/// up, the first of its kind does both, and the one after has nothing. "[Such] spells you cast this turn": each has it.
#[test]
fn a_resolved_effect_gives_it_to_the_next_such_spell_or_to_each() {
    for (index, second) in [(NEXT, false), (EACH, true)] {
        let mut g = game();
        give(&mut g, index, YOU, Words::NONE);
        // In hand before the first question: a card put there behind one is not in what was offered.
        let [goblin, first, next] = [&GOBLIN, &ELEMENTAL, &ELEMENTAL].map(|def| put(&mut g, def, Zone::hand(YOU)));
        let has = |g: &mut Game, card| {
            let spell = cast(g, card, plain);
            let has = has_it(g, spell);
            let before = life(g);
            settle(g);
            assert_eq!(life(g) - before, i32::from(has));
            has
        };
        assert!(!has(&mut g, goblin));
        assert_eq!(lasting_gains(&g), 1, "a Goblin does not use it up");
        assert!(has(&mut g, first));
        assert_eq!(lasting_gains(&g), usize::from(second));
        assert_eq!(has(&mut g, next), second);
    }
}

/// Two such effects both apply to one spell, which has the ability twice; two of "the next" are both used up by it.
#[test]
fn two_resolved_effects_both_apply_to_one_spell() {
    for (indices, left) in [([NEXT, NEXT], 0), ([NEXT, EACH], 1)] {
        let mut g = game();
        for index in indices {
            give(&mut g, index, YOU, Words::NONE);
        }
        let card = put(&mut g, &ELEMENTAL, Zone::hand(YOU));
        let spell = cast(&mut g, card, plain);
        assert_eq!((times(&g, spell), lasting_gains(&g)), (2, left));
        let before = life(&g);
        settle(&mut g);
        assert_eq!(life(&g), before + 2);
    }
}

/// It is for the spells of the player it was made for, and another player's spell neither has it nor uses it up.
#[test]
fn a_resolved_effect_is_for_its_own_players_spells() {
    let mut g = game();
    give(&mut g, NEXT, PlayerId(1), Words::NONE);
    let card = put(&mut g, &ELEMENTAL, Zone::hand(YOU));
    let spell = cast(&mut g, card, plain);
    assert_eq!((times(&g, spell), lasting_gains(&g)), (0, 1));
}

/// The effect reads the words its text had as it resolved (CR 608.2h): made as "Goblin", it is for a Goblin.
#[test]
fn a_resolved_effect_keeps_the_words_it_was_made_with() {
    let mut g = game();
    let words = Words::NONE.changed(Word::Subtype(Subtype::Elemental), Word::Subtype(Subtype::Goblin));
    give(&mut g, EACH, YOU, words);
    let [elemental, goblin] = [&ELEMENTAL, &GOBLIN].map(|def| put(&mut g, def, Zone::hand(YOU)));
    for (card, has) in [(elemental, false), (goblin, true)] {
        let spell = cast(&mut g, card, plain);
        assert_eq!(has_it(&g, spell), has, "a Goblin gains it, an Elemental does not");
        settle(&mut g);
    }
}

/// A cast taken back whole gives the effect back (CR 734.1), exactly.
#[test]
fn an_effect_used_up_is_there_again_once_the_cast_is_taken_back() {
    let mut g = game();
    give(&mut g, NEXT, YOU, Words::NONE);
    let card = put(&mut g, &ELEMENTAL, Zone::hand(YOU));
    g.run();
    let mark = g.state.mark();
    let before = g.state.clone();
    cast(&mut g, card, plain);
    assert_eq!(lasting_gains(&g), 0);
    g.state.revert(mark);
    assert_eq!(lasting_gains(&g), 1);
    assert!(g.state == before);
}

/// A "when you cast this spell" given to a spell triggers as it is cast (CR 601.2i, 702.85a) in a game no permanent's static
/// ability has touched: given by a resolved effect, and by a static ability of the spell itself (CR 113.6).
#[test]
fn a_cast_trigger_given_to_the_spell_triggers_with_no_static_ability_in_play() {
    for (def, given) in [(&ELEMENTAL, true), (&SELF_GIVER, false)] {
        let mut g = game();
        if given {
            give(&mut g, EACH_CAST, YOU, Words::NONE);
        }
        let card = put(&mut g, def, Zone::hand(YOU));
        // No permanent has a static ability; only `put`, which does not look, says one may have.
        g.state.statics_seen = false;
        let before = life(&g);
        cast(&mut g, card, plain);
        assert!(!g.state.statics_seen, "{}", def.name);
        settle(&mut g);
        assert_eq!(life(&g), before + 1, "{}", def.name);
    }
}

/// "The next spell you cast this turn has improvise" (CR 702.126a, 611.2f): a spell judged before it is cast has it, so its cast is
/// offered; the spell has it on the stack as its {2} is paid by tapping two artifacts, and uses up every such effect, two being
/// redundant (CR 702.126c). A copy of it has not (CR 707.2), and neither does the next spell. Convoke, delve and assist are given
/// the same way.
#[test]
fn the_next_spell_has_a_way_to_pay_given_by_a_resolved_effect() {
    let mut g = game();
    let [card, next] = [&COSTLY, &COSTLY].map(|def| put(&mut g, def, Zone::hand(YOU)));
    let relics = [&RELIC, &RELIC].map(|def| put(&mut g, def, Zone::BATTLEFIELD));
    let mark = g.state.mark();
    assert_eq!(paid_with(&mut g, card), PayWith::NONE);
    for (index, with) in [
        (1, PayWith { convoke: true, ..PayWith::NONE }),
        (2, PayWith { delve: true, ..PayWith::NONE }),
        (3, PayWith { assist: true, ..PayWith::NONE }),
    ] {
        give_to_pay(&mut g, index);
        assert_eq!(paid_with(&mut g, card), with);
        g.state.revert(mark);
        assert_eq!(paid_with(&mut g, card), PayWith::NONE, "the effect is undone");
    }
    give_to_pay(&mut g, IMPROVISE);
    give_to_pay(&mut g, IMPROVISE);
    let option = casts(&mut g, card).into_iter().next().expect("two artifacts pay {2}");
    let r = g.pending().cloned().expect("priority");
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    let mut tapped = 0;
    let spell = loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let RequestKind::PayCosts { options, .. } = &r.kind else { break g.state.obj(card).became.expect("it was cast") };
        let tap = options.iter().find(|o| o.kind == ActionKind::TapToPay && o.index == PAY_IMPROVISE);
        tapped += u32::from(tap.is_some());
        let pay = tap.or_else(|| options.iter().find(|o| o.kind == ActionKind::ConfirmCasting)).expect("something pays").clone();
        g.answer(r.id, r.player, Answer::Act(Action::of(&pay))).expect("a legal answer");
    };
    assert_eq!((tapped, relics.map(|r| g.state.obj(r).tapped)), (2, [true, true]));
    assert_eq!((times(&g, spell), lasting_gains(&g)), (2, 0), "one spell uses both up");
    assert!(paid_with(&mut g, spell).improvise && !paid_with(&mut g, next).any());
    let copy = meanwhile(&mut g, |cx| ops::copy_spell(cx, spell, YOU, false)).ok().flatten().expect("the spell is copied");
    assert!(!paid_with(&mut g, copy).any(), "a copy has not what an effect gave the spell");
    // An effect that takes the spell's abilities takes improvise from it (CR 613.1f).
    cantrip_api::Game::add_effect(&mut cx(&mut g), spell, spell, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert!(!paid_with(&mut g, spell).any());
}

/// Casts `card` with three {C} in the pool, answering each optional cost offered in turn by `pays`: the spell, and how many were
/// offered.
fn cast_paying(g: &mut Game, card: ObjectId, pays: &[bool]) -> (ObjectId, usize) {
    g.state.add_mana(YOU, Mana::C, 3, ObjectId::NONE, None, ManaLasts::Step, false);
    let option = casts(g, card).into_iter().find(plain).expect("the cast is offered");
    let r = g.pending().cloned().expect("priority");
    g.answer(r.id, r.player, Answer::Act(Action::of(&option))).expect("a legal answer");
    let mut offered = 0;
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::ChooseModes { additional_cost: true, .. } => {
                offered += 1;
                Answer::Modes(vec![u8::from(pays[offered - 1])])
            }
            RequestKind::PayCosts { options, .. } => {
                let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("the pool pays");
                Answer::Act(Action::of(pay))
            }
            _ => break,
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
    (g.state.obj(card).became.expect("it was cast"), offered)
}

/// CR 702.175a, 607.2h: the permanent's enters trigger triggers once for each instance the spell had whose own cost was paid -
/// neither, either or both of two - and not at all when none was.
#[test]
fn an_enters_trigger_with_a_cost_paid_as_the_spell_is_cast_is_for_its_own_payment() {
    for (pays, gained) in [([false, false], 0), ([true, false], 1), ([false, true], 1), ([true, true], 2)] {
        let mut g = game();
        put(&mut g, &OFFERER, Zone::BATTLEFIELD);
        put(&mut g, &OFFERER, Zone::BATTLEFIELD);
        let card = put(&mut g, &GOBLIN, Zone::hand(YOU));
        let before = life(&g);
        let (_, offered) = cast_paying(&mut g, card, &pays);
        assert_eq!(offered, 2);
        assert_eq!(life(&g), before, "it is not for the cast");
        settle(&mut g);
        assert_eq!(life(&g), before + gained, "{pays:?}");
    }
}

/// Beside an option of the spell's own that triggers on the cast (CR 702.153a), each is paid for itself, though the permanent has
/// both abilities and the cast's trigger is over: the permanent's is announced first, whatever order the spell has them in.
#[test]
fn it_is_told_from_an_option_that_triggers_on_the_cast() {
    for (pays, gained) in [([true, false], 1), ([false, true], 10), ([true, true], 11)] {
        let mut g = game();
        put(&mut g, &OFFERER, Zone::BATTLEFIELD);
        let card = put(&mut g, &CASTER, Zone::hand(YOU));
        let before = life(&g);
        cast_paying(&mut g, card, &pays);
        settle(&mut g);
        assert_eq!(life(&g), before + gained, "{pays:?}");
    }
}

/// The spell keeps what it gained and paid for once the giver has left (CR 610.5, 400.7a). One that has lost the ability as it
/// enters has nothing to trigger (CR 603.6a), and a permanent that was never cast paid nothing (CR 607.2h).
#[test]
fn it_needs_the_ability_as_the_permanent_enters_and_not_its_giver() {
    for (stripped, gained) in [(false, 1), (true, 0)] {
        let mut g = game();
        let giver = put(&mut g, &OFFERER, Zone::BATTLEFIELD);
        let card = put(&mut g, &GOBLIN, Zone::hand(YOU));
        let before = life(&g);
        cast_paying(&mut g, card, &[true]);
        meanwhile(&mut g, |cx| {
            ops::move_to(cx, giver, Zone::graveyard(YOU));
            if stripped {
                put(cx.g, &STRIPPER, Zone::BATTLEFIELD);
            }
        });
        settle(&mut g);
        assert_eq!(life(&g), before + gained, "stripped {stripped}");
    }
}
