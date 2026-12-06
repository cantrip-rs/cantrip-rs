//! #3736: a question its card words (`Question`) says what the text asking it says now (CR 612.1). The core captures the
//! words of that text as it asks (`Request::words`) - a resolving ability's own text as it was put on the stack (CR 113.7a),
//! so a text change made in response leaves the question as the ability will act - and the prompt reads the question, its
//! detail and its buttons through them. A question in a rule's own words (`Question::by_rule`) is never changed. #3826: so
//! does a search's or a choice's caption (`Selection::kind`) and a target slot's label (`TargetSpec::label`). #3846: so do
//! the permanents an attack costs (`AttackPayment::one`, `many`) and a replacement effect's hint (`ReplacementDef::hint`),
//! each in the words of the text it comes from. #3851: so does each mode of a choice of modes (`Label::Mode`).

use cantrip_engine::*;
use cantrip_host::handles::HandleSpace;
use cantrip_host::prompt::prompt;
use cantrip_host::protocol::*;
use cantrip_mechanics::effects::ask_may;

const YOU: PlayerId = PlayerId(0);

static FILLER: CardDef = CardDef { name: "Worded Question Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

static CREATE: Question = Question::new("CreateToken", "create a 1/1 green Elf Warrior token?", "A 1/1 green Elf Warrior creature token", "Create an Elf Warrior", "Don't");
static SPIRIT: Question = Question::new("PutCounters", "put the counters on it instead of creating a Spirit token?", "", "Put counters", "Create a token").by_rule();

fn may_create(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    ask_may(g, item.controller, item.object, Purpose::Ask(&CREATE))?;
    Ok(())
}

fn may_endure(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    ask_may(g, item.controller, item.object, Purpose::Ask(&SPIRIT))?;
    Ok(())
}

/// Elf becomes Goblin in this object's text (Artificial Evolution's effect, CR 612.1).
fn evolve(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::text_change::change(g, item.object, item.object, (Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin)), Duration::Indefinite);
    Ok(())
}

/// "Search your library for an Elf card": the search's caption, worded as printed.
fn search_elf(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::library::find_to_hand(g, item.controller, item.object, Selection::new(Count::UpTo(1)).called("Elf"), false)?;
    Ok(())
}

/// "Choose a green Elf artifact you control": the choice's caption, worded as printed.
fn choose_green_elf(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let mine = g.permanents_of(item.controller);
    cantrip_mechanics::choose::select(g, item.controller, item.object, Purpose::Choose, mine, Selection::new(Count::UpTo(1)).called("green Elf artifact"))?;
    Ok(())
}

/// A choice in a rule's own words (amass's "Army", CR 701.47a): never read through the card's.
fn choose_army(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let mine = g.permanents_of(item.controller);
    cantrip_mechanics::choose::select(g, item.controller, item.object, Purpose::Choose, mine, Selection::new(Count::UpTo(1)).called("Army").by_rule())?;
    Ok(())
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// "When you do, choose any target for the Elf to deal damage to" (CR 603.12): its targets are chosen in the words of the
/// text that made it.
fn when_you_do(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

/// "{0}: You may create a 1/1 green Elf Warrior creature token.", a question in a keyword's words naming a Spirit, a text
/// change of its own, a search, a choice and a target slot its text words, and a choice in a rule's words.
static MAKER: CardDef = CardDef {
    name: "Worded Question Maker",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(Cost::NONE, may_create, "{0}: You may create a 1/1 green Elf Warrior creature token."),
        ability(Cost::NONE, may_endure, "{0}: Endure 1."),
        ability(Cost::NONE, evolve, "{0}: Change the text of this artifact by replacing all instances of Elf with Goblin."),
        ability(Cost::NONE, search_elf, "{0}: Search your library for an Elf card, put it into your hand, then shuffle."),
        ability(Cost::NONE, choose_green_elf, "{0}: Choose a green Elf artifact you control."),
        ability(Cost::NONE, when_you_do, "{0}: When you do, choose any target for the Elf to deal damage to."),
        ability(Cost::NONE, choose_army, "{0}: Amass Elves 1."),
    ],
    delayed: &[delayed_trigger(nothing, "When you do, choose any target for the Elf to deal damage to.")
        .targets(&[cantrip_mechanics::targets::ANY.labelled("Any target for the Elf to deal damage to")])],
    ..CardDef::BLANK
};

/// Elf becomes Goblin in the Maker's text for as long as this artifact is on the battlefield (CR 611.2b, 612.1).
fn evolve_the_maker(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let maker = g.state().battlefield().iter().copied().find(|&id| g.chars(id).name == MAKER.name).expect("the Maker");
    cantrip_mechanics::text_change::change(g, item.object, maker, (Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin)), Duration::WhileSourceOnBattlefield);
    Ok(())
}

/// "{0}: Elf becomes Goblin in the Maker's text for as long as this artifact is on the battlefield." and "Sacrifice this
/// artifact:", which ends it.
static CHANGER: CardDef = CardDef {
    name: "Worded Question Changer",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(Cost::NONE, evolve_the_maker, "{0}: Change the Maker's text by replacing all instances of Elf with Goblin for as long as this artifact remains on the battlefield."),
        ability(SACRIFICE_THIS, nothing, "Sacrifice this artifact: Nothing."),
    ],
    ..CardDef::BLANK
};

fn game() -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &MAKER, &CHANGER])));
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
    let maker = g.state.push_obj(Obj::new(g.cards.id_of(&MAKER), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, maker);
    (g, maker)
}

/// Elf becomes Goblin in `id`'s text (Artificial Evolution's effect, CR 612.1).
fn elf_to_goblin(g: &mut Game, id: ObjectId) {
    let timestamp = g.state.timestamp();
    g.state.effect_push(ContinuousEffect {
        source: id,
        controller: YOU,
        timestamp,
        affected: id,
        kind: EffectKind::ChangeText { from: Word::Subtype(Subtype::Elf), to: Word::Subtype(Subtype::Goblin) },
        duration: Duration::Indefinite,
        words: Words::NONE,
    });
}

/// Activates `maker`'s abilities `indexes`, each in response to the one before, then passes until the "you may".
fn ask(g: &mut Game, maker: ObjectId, indexes: &[u8]) -> (Request, MayPrompt) {
    let mut indexes = indexes.iter();
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::May { .. } => {
                let PromptPayload::MayPromptMessage(p) = prompt(g, &r, &mut HandleSpace::new()).expect("a prompt").0 else { panic!("a may") };
                return (r, p);
            }
            RequestKind::Priority { options } if r.player == YOU => match indexes.next() {
                Some(&index) => Answer::Act(Action::of(options.iter().find(|o| o.source == Some(maker) && o.index == index).expect("offered"))),
                None => Answer::Pass,
            },
            RequestKind::Priority { .. } => Answer::Pass,
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
}

#[test]
fn a_worded_question_says_the_words_its_source_has() {
    let (mut g, maker) = game();
    elf_to_goblin(&mut g, maker);
    let (r, p) = ask(&mut g, maker, &[0]);
    assert_eq!(r.words().subtype(Subtype::Elf), Subtype::Goblin, "the core captured the words of the text asking");
    assert_eq!(p.question, "create a 1/1 green Goblin Warrior token?");
    assert_eq!(p.detail, "A 1/1 green Goblin Warrior creature token");
    assert_eq!((p.yes.as_str(), p.no.as_str()), ("Create a Goblin Warrior", "Don't"));
}

/// The ability's text is as it was put on the stack (CR 113.7a): a text change made in response changes neither what it
/// makes nor what it asks.
#[test]
fn a_worded_question_keeps_the_words_its_ability_was_put_on_the_stack_with() {
    let (mut g, maker) = game();
    let (r, p) = ask(&mut g, maker, &[0, 2]);
    assert_eq!(Query::words(&g, maker).subtype(Subtype::Elf), Subtype::Goblin, "the source's text changed in response");
    assert!(r.words.is_none(), "printed: nothing captured, nothing allocated");
    assert_eq!(p.question, "create a 1/1 green Elf Warrior token?");
    assert_eq!(p.yes, "Create an Elf Warrior");
}

#[test]
fn a_question_in_a_rules_own_words_is_never_changed() {
    let (mut g, maker) = game();
    let timestamp = g.state.timestamp();
    g.state.effect_push(ContinuousEffect {
        source: maker,
        controller: YOU,
        timestamp,
        affected: maker,
        kind: EffectKind::ChangeText { from: Word::Subtype(Subtype::Spirit), to: Word::Subtype(Subtype::Goblin) },
        duration: Duration::Indefinite,
        words: Words::NONE,
    });
    let (r, p) = ask(&mut g, maker, &[1]);
    assert!(r.words.is_none(), "no words are captured for a rule's question");
    assert_eq!(p.question, "put the counters on it instead of creating a Spirit token?");
}

/// `from` becomes `to` in `id`'s text (CR 612.1).
fn change(g: &mut Game, id: ObjectId, from: Word, to: Word) {
    let timestamp = g.state.timestamp();
    g.state.effect_push(ContinuousEffect {
        source: id,
        controller: YOU,
        timestamp,
        affected: id,
        kind: EffectKind::ChangeText { from, to },
        duration: Duration::Indefinite,
        words: Words::NONE,
    });
}

/// Activates `maker`'s abilities `indexes`, each in response to the one before, then passes until the first question that
/// is not for priority: the request and its prompt.
fn first_question(g: &mut Game, maker: ObjectId, indexes: &[u8]) -> (Request, PromptPayload) {
    let mut indexes = indexes.iter();
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { options } if r.player == YOU => match indexes.next() {
                Some(&index) => Answer::Act(Action::of(options.iter().find(|o| o.source == Some(maker) && o.index == index).expect("offered"))),
                None => Answer::Pass,
            },
            RequestKind::Priority { .. } => Answer::Pass,
            _ => {
                let p = prompt(g, &r, &mut HandleSpace::new()).expect("a prompt").0;
                return (r, p);
            }
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
}

/// #3826: a search's caption, a choice's and a target slot's label are worded as printed, and read through the words the
/// core captured of the text asking (`Request::words`, CR 612.1) where they are shown.
#[test]
fn a_search_a_choice_and_a_target_label_say_the_words_their_source_has() {
    let kind = |p: PromptPayload| match p {
        PromptPayload::SearchLibraryPromptMessage(p) => p.kind,
        PromptPayload::ChooseCardsPromptMessage(p) => p.kind,
        PromptPayload::ChooseTargetPromptMessage(p) => p.text,
        other => panic!("{other:?}"),
    };
    for (index, printed, changed) in [
        (3, "Elf", "Goblin"),
        (4, "green Elf artifact", "green Goblin artifact"),
        (5, "Any target for the Elf to deal damage to", "Any target for the Goblin to deal damage to"),
    ] {
        let (mut g, maker) = game();
        let (r, p) = first_question(&mut g, maker, &[index]);
        assert!(r.words.is_none(), "printed: nothing captured, nothing allocated");
        assert_eq!(kind(p), printed);

        let (mut g, maker) = game();
        elf_to_goblin(&mut g, maker);
        let (r, p) = first_question(&mut g, maker, &[index]);
        assert_eq!(r.words().subtype(Subtype::Elf), Subtype::Goblin, "the core captured the words of the text asking");
        assert_eq!(kind(p), changed);
    }
    // A color word.
    let (mut g, maker) = game();
    change(&mut g, maker, Word::Color(Color::Green), Word::Color(Color::Blue));
    let (_, p) = first_question(&mut g, maker, &[4]);
    assert_eq!(kind(p), "blue Elf artifact");
}

/// A resolving ability's choice reads its text as it was put on the stack (CR 113.7a), and a reflexive ability's targets
/// the text that made it (CR 603.12): a text change made in response changes neither what they do nor what they say.
#[test]
fn a_search_and_a_reflexive_label_keep_the_words_their_ability_was_put_on_the_stack_with() {
    let (mut g, maker) = game();
    let (r, p) = first_question(&mut g, maker, &[3, 2]);
    assert_eq!(Query::words(&g, maker).subtype(Subtype::Elf), Subtype::Goblin, "the source's text changed in response");
    assert!(r.words.is_none());
    let PromptPayload::SearchLibraryPromptMessage(p) = p else { panic!("a search") };
    assert_eq!(p.kind, "Elf");

    let (mut g, maker) = game();
    let (r, p) = first_question(&mut g, maker, &[5, 2]);
    assert_eq!(Query::words(&g, maker).subtype(Subtype::Elf), Subtype::Goblin, "the source's text changed in response");
    assert!(r.words.is_none(), "the reflexive ability's words are its maker's, printed");
    let PromptPayload::ChooseTargetPromptMessage(p) = p else { panic!("targets") };
    assert_eq!(p.text, "Any target for the Elf to deal damage to");
}

/// A choice in a rule's own words (`Selection::by_rule`: amass's Army) captures nothing and is never changed.
#[test]
fn a_choice_in_a_rules_own_words_is_never_changed() {
    let (mut g, maker) = game();
    change(&mut g, maker, Word::Subtype(Subtype::Army), Word::Subtype(Subtype::Goblin));
    let (r, p) = first_question(&mut g, maker, &[6]);
    assert!(r.words.is_none(), "no words are captured for a rule's caption");
    let PromptPayload::ChooseCardsPromptMessage(p) = p else { panic!("a choice") };
    assert_eq!(p.kind, "Army");
}

/// Takes `acts` in order - each `(object, ability, respond)`: on an empty stack, or with `respond` in response to what is
/// on it - passing otherwise, until the first question that is not for priority: the request and its prompt.
fn play(g: &mut Game, acts: &[(ObjectId, u8, bool)]) -> (Request, PromptPayload) {
    let mut acts = acts.iter().peekable();
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { options } if r.player == YOU => match acts.peek() {
                Some(&&(object, index, respond)) if respond != g.state.stack.is_empty() => {
                    acts.next();
                    Answer::Act(Action::of(options.iter().find(|o| o.source == Some(object) && o.index == index).expect("offered")))
                }
                None if g.state.stack.is_empty() => panic!("nothing left to do and no question"),
                _ => Answer::Pass,
            },
            RequestKind::Priority { .. } => Answer::Pass,
            _ => {
                let p = prompt(g, &r, &mut HandleSpace::new()).expect("a prompt").0;
                return (r, p);
            }
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
}

/// The core looks words up only once a text-changing effect has been made in the game (`GameState::text_changed`), and
/// from then on: questions asked before it capture none; a search put on the stack under the change and resolving after
/// the change has ended still says the words it was put on the stack with (CR 113.7a); and moving through the game-log
/// tree (`Game::goto`) to before the first change, and back, puts the guard where it was.
#[test]
fn words_are_looked_up_once_a_text_change_has_been_made_and_kept_after_it_ends() {
    let (mut g, maker) = game();
    let changer = g.state.push_obj(Obj::new(g.cards.id_of(&CHANGER), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, changer);
    let search_kind = |p: PromptPayload| match p {
        PromptPayload::SearchLibraryPromptMessage(p) => p.kind,
        other => panic!("{other:?}"),
    };

    // An earlier question, with no text change yet: nothing captured, nothing looked up.
    let (r, p) = play(&mut g, &[(maker, 3, false)]);
    assert!(!g.state.text_changed && r.words.is_none());
    assert_eq!(search_kind(p), "Elf");
    let before = g.checkpoint();
    g.answer(r.id, r.player, Answer::Cards(Vec::new())).expect("nothing found");

    // The change arrives; the search goes on the stack under it; the Changer is sacrificed in response, ending it.
    let (r, p) = play(&mut g, &[(changer, 0, false), (maker, 3, false), (changer, 1, true)]);
    assert!(g.state.text_changed, "a text-changing effect has been made");
    assert!(!g.state.effects.iter().any(|e| matches!(e.kind, EffectKind::ChangeText { .. })), "and has ended");
    assert_eq!(Query::words(&g, maker).subtype(Subtype::Elf), Subtype::Elf, "the Maker reads its printed words again");
    assert_eq!(r.words().subtype(Subtype::Elf), Subtype::Goblin, "the search was put on the stack with Goblin");
    assert_eq!(search_kind(p), "Goblin");
    let after = g.checkpoint();

    g.goto(before);
    assert!(!g.state.text_changed, "before the first change, no change has been made");
    let r = g.pending().cloned().expect("the first search");
    assert!(r.words.is_none());
    g.goto(after);
    assert!(g.state.text_changed);
    let r = g.pending().cloned().expect("the second search");
    assert_eq!(r.words().subtype(Subtype::Elf), Subtype::Goblin);
}

/// "A green Elf" as this rule's source's text names it now (CR 612.1).
fn green_elf(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let words = q.words(asker.source);
    q.chars(id).has_subtype(words.subtype(Subtype::Elf)) && q.chars(id).colors.has(words.color(Color::Green))
}

fn this_attacks(_: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    attacker == asker.source
}

/// "This creature can't attack unless you sacrifice a green Elf" (Leviathan's cost, CR 508.1h, worded with a creature type
/// and a color word).
static TAXED: CardDef = CardDef {
    name: "Worded Attack Taxed",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    attack_cost_rules: &[AttackPayment { applies: this_attacks, cost: Cost::sacrifice(1, green_elf), grouped: false, one: "a green Elf", many: "green Elves" }],
    ..CardDef::BLANK
};

/// A game at its first declaration of attackers, the Taxed able to attack and `change` made to its text first (none for
/// printed words): the request and its prompt.
fn at_the_attack(change: Option<(Word, Word)>) -> (Game, Request, DeclareAttackersPrompt, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &TAXED])));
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
    let taxed = g.state.push_obj(Obj::new(g.cards.id_of(&TAXED), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, taxed);
    if let Some((from, to)) = change {
        self::change(&mut g, taxed, from, to);
    }
    let (r, p) = first_question(&mut g, taxed, &[]);
    let PromptPayload::DeclareAttackersPromptMessage(p) = p else { panic!("a declaration of attackers: {p:?}") };
    (g, r, p, taxed)
}

/// #3846: what an attack costs in permanents is worded as printed (`AttackPayment::one`, `many`) and shown read through the
/// words its rule read them by (`AttackSacrifice::words`, captured as the declaration is asked): the cost listed on the
/// prompt, the verdict on a declaration and why it can't be paid. Printed words capture nothing.
#[test]
fn an_attack_cost_says_the_permanents_its_text_names_now() {
    let sacrificed = |r: &Request| match &r.kind {
        RequestKind::DeclareAttackers { requirements, .. } => requirements.sacrifices.iter().map(|s| s.words).collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    for (change, one) in [
        (None, "a green Elf"),
        (Some((Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin))), "a green Goblin"),
        (Some((Word::Color(Color::Green), Word::Color(Color::Blue))), "a blue Elf"),
    ] {
        let (g, r, p, taxed) = at_the_attack(change);
        assert_eq!(sacrificed(&r).iter().all(Words::is_printed), change.is_none(), "words captured only under a text change");
        assert_eq!(p.costs.iter().map(|c| c.nonmana.as_str()).collect::<Vec<_>>(), [format!("sacrifice {one}")]);
        let RequestKind::DeclareAttackers { players, .. } = &r.kind else { unreachable!() };
        let attack = [(taxed, Target::Player(players[0]))];
        let verdict = cantrip_host::prompt::attacks_verdict_of(&g, &r, &attack, &mut HandleSpace::new()).expect("a verdict");
        assert_eq!(verdict.nonmana, format!("sacrifice {one}"));
        assert_eq!(verdict.issue.map(|i| i.words), Some(format!("can't attack: the cost to sacrifice {one} for it can't be paid")));
    }
}

/// "If you would draw a card, ... instead" (CR 614.1a), its hint worded by its card (`ReplacementDef::hint`).
static HINTED: CardDef = CardDef {
    name: "Worded Hint Elf Drawer",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Draw, cantrip_mechanics::replacements::you_would_draw_a_card, cantrip_mechanics::replacements::instead_of_drawing, "draws nothing, a green Elf says instead")],
    ..CardDef::BLANK
};

/// The same, its hint in a keyword's own words (`ReplacementDef::by_rule`).
static BY_RULE: CardDef = CardDef {
    name: "Worded Hint Rule",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Draw, cantrip_mechanics::replacements::you_would_draw_a_card, cantrip_mechanics::replacements::instead_of_drawing, "an Elf rule: draws nothing instead").by_rule()],
    ..CardDef::BLANK
};

fn draw_one(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::effects::draw(g, item, 1)?;
    Ok(())
}

fn applies_to_your_draw(_: &dyn Query, asker: &Asker, _: ObjectId, p: &Proposal) -> bool {
    matches!(p, Proposal::Draw(d) if d.player == asker.controller)
}

fn instead(_: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
    if let Proposal::Draw(d) = p {
        d.replaced = true;
    }
}

/// "{0}: Until end of turn, if you would draw a card, draw nothing instead." (a resolved effect, CR 611.2), and "{0}: Draw a
/// card."
fn shield(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let kind = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::None, value: 0 };
    g.add_effect(item.object, item.object, kind, Duration::EndOfTurn);
    Ok(())
}

/// "{0}: Prevent all damage from green Elves that would be dealt to this artifact this turn." (CR 615, 611.2)
fn ward_off(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let kind = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::Object(item.object), shield: Shield::All };
    g.add_effect(item.object, item.object, kind, Duration::EndOfTurn);
    Ok(())
}

static GRANTER: CardDef = CardDef {
    name: "Worded Hint Granter",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(Cost::NONE, shield, "{0}: Until end of turn, if you would draw a card, a green Elf says you draw nothing instead."),
        ability(Cost::NONE, draw_one, "{0}: Draw a card."),
        ability(Cost::NONE, ward_off, "{0}: Prevent all damage from green Elves that would be dealt to this artifact this turn."),
    ],
    granted_replacements: &[granted_replacement(ReplacementKind::Draw, applies_to_your_draw, instead, "draws nothing, a green Elf says instead")],
    granted_preventions: &[GrantedPreventionDef { damage: "damage from green Elves", ..cantrip_mechanics::prevention::ANY_DAMAGE }],
    ..CardDef::BLANK
};

/// Elf becomes Goblin in the Granter's text for as long as this artifact is on the battlefield (CR 611.2b, 612.1).
fn evolve_the_granter(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let granter = g.state().battlefield().iter().copied().find(|&id| g.chars(id).name == GRANTER.name).expect("the Granter");
    cantrip_mechanics::text_change::change(g, item.object, granter, (Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin)), Duration::WhileSourceOnBattlefield);
    Ok(())
}

static GRANTER_CHANGER: CardDef = CardDef {
    name: "Worded Hint Changer",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(Cost::NONE, evolve_the_granter, "{0}: Change the Granter's text by replacing all instances of Elf with Goblin for as long as this artifact remains on the battlefield."),
        ability(SACRIFICE_THIS, nothing, "Sacrifice this artifact: Nothing."),
    ],
    ..CardDef::BLANK
};

/// A game with the Granter and `others` on the battlefield: each one's id, the Granter first.
fn with_hints(others: &[&'static CardDef]) -> (Game, Vec<ObjectId>) {
    let mut cards: Vec<&'static CardDef> = vec![&FILLER, &GRANTER];
    cards.extend(others);
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new(cards.clone())));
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
    let ids = cards[1..]
        .iter()
        .map(|&def| {
            let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::BATTLEFIELD));
            g.state.zone_push(Zone::BATTLEFIELD, id);
            id
        })
        .collect();
    (g, ids)
}

/// The hints of the first choice of which replacement effect applies, `acts` taken first (`play`).
fn hints(g: &mut Game, acts: &[(ObjectId, u8, bool)]) -> (Request, Vec<String>) {
    let (r, p) = play(g, acts);
    let PromptPayload::ChooseReplacementPromptMessage(p) = p else { panic!("which replacement applies: {p:?}") };
    (r, p.hints)
}

fn hint_words(r: &Request) -> &[Option<(CardId, Words)>] {
    match &r.kind {
        RequestKind::ChooseReplacement { hint_words, .. } => hint_words,
        other => panic!("{other:?}"),
    }
}

/// #3846: a replacement effect's hint is worded as printed and shown read through the words of the text it comes from
/// (`RequestKind::ChooseReplacement::hint_words`, captured as the choice is asked): a static ability's, its source's words
/// now, under a creature type's change and a color word's; a hint in a keyword's own words never. Printed words capture
/// nothing.
#[test]
fn a_replacement_hint_says_the_words_its_text_has() {
    for (change, hint) in [
        (None, "draws nothing, a green Elf says instead"),
        (Some((Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin))), "draws nothing, a green Goblin says instead"),
        (Some((Word::Color(Color::Green), Word::Color(Color::Blue))), "draws nothing, a blue Elf says instead"),
    ] {
        let (mut g, ids) = with_hints(&[&HINTED, &BY_RULE]);
        let (granter, hinted, by_rule) = (ids[0], ids[1], ids[2]);
        if let Some((from, to)) = change {
            self::change(&mut g, hinted, from, to);
            self::change(&mut g, by_rule, Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin));
        }
        let (r, shown) = hints(&mut g, &[(granter, 1, false)]);
        assert_eq!(hint_words(&r).is_empty(), change.is_none(), "words captured only under a text change: {:?}", hint_words(&r));
        assert!(shown.iter().any(|h| h == hint), "{shown:?}");
        assert!(shown.iter().any(|h| h == "an Elf rule: draws nothing instead"), "a keyword's hint is never changed: {shown:?}");
    }
}

/// Activates `object`'s ability `index` on an empty stack and passes until it has resolved and the stack is empty again.
fn resolve(g: &mut Game, object: ObjectId, index: u8) {
    let mut acted = false;
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
        let answer = if r.player == YOU && g.state.stack.is_empty() {
            if acted {
                return;
            }
            acted = true;
            Answer::Act(Action::of(options.iter().find(|o| o.source == Some(object) && o.index == index).expect("offered")))
        } else {
            Answer::Pass
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
}

/// A resolved effect's hint says the words it was made with (CR 611.2c), whatever its source's text says since: made under
/// a change that has ended since, it says Goblin; made before a change, Elf.
#[test]
fn a_resolved_replacement_hint_keeps_the_words_its_effect_was_made_with() {
    let granted = |shown: &[String], creature: &str| shown.iter().filter(|h| **h == format!("draws nothing, a green {creature} says instead")).count();

    let (mut g, ids) = with_hints(&[&HINTED, &GRANTER_CHANGER]);
    let (granter, changer) = (ids[0], ids[2]);
    resolve(&mut g, changer, 0);
    resolve(&mut g, granter, 0);
    resolve(&mut g, granter, 2);
    resolve(&mut g, changer, 1);
    assert_eq!(Query::words(&g, granter), Words::NONE, "the change has ended");
    // The effects shown on the permanent they are about, the replacement by its hint and the prevention by the damage it
    // prevents, in their words too.
    let mut handles = HandleSpace::new();
    let names = ["You".to_string(), "Opponent".to_string()];
    let empty = std::collections::HashSet::new();
    let view = cantrip_host::view::player_view(&g, YOU, &mut handles, &names, &[false, false], &empty, &empty, &empty);
    let on_it = &view.objects.iter().find(|o| o.handle == handles.handle(granter)).expect("the Granter").granted_abilities;
    assert!(on_it.iter().any(|a| a.text.starts_with("draws nothing, a green Goblin says instead")), "{on_it:?}");
    assert!(on_it.iter().any(|a| a.text.starts_with("Prevent all damage from green Goblins that would be dealt to it")), "{on_it:?}");
    let (r, shown) = hints(&mut g, &[(granter, 1, false)]);
    assert_eq!((granted(&shown, "Goblin"), granted(&shown, "Elf")), (1, 1), "the effect's and the Hinted's own: {shown:?}");
    assert_eq!(hint_words(&r).iter().filter(|w| w.is_some()).count(), 1, "the effect's words, the Hinted's printed");

    let (mut g, ids) = with_hints(&[&HINTED, &GRANTER_CHANGER]);
    let (granter, changer) = (ids[0], ids[2]);
    resolve(&mut g, granter, 0);
    resolve(&mut g, changer, 0);
    assert_eq!(Query::words(&g, granter).subtype(Subtype::Elf), Subtype::Goblin, "the Granter's text changed since");
    let (r, shown) = hints(&mut g, &[(granter, 1, false)]);
    assert_eq!(granted(&shown, "Elf"), 2, "{shown:?}");
    assert!(g.state.text_changed && hint_words(&r).is_empty(), "every hint printed: nothing kept");
}

/// Two modes, the first named (a label leading it, CR 207.2c-d) and naming a creature type and a color word, the second a
/// basic land type.
static MODES: ModalDef = modes(&[
    mode(nothing, "Elf Feast \u{2014} Create a 1/1 green Elf Warrior creature token."),
    mode(nothing, "Search your library for a basic Forest card, put it onto the battlefield tapped, then shuffle."),
]);

/// "When you do, choose one — ..." (CR 603.12): its modes are chosen as it is put on the stack, in the words of the text
/// that made it.
fn when_you_do_choose(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

/// Green becomes blue in this object's text (Sleight of Mind's effect, CR 612.1).
fn bleach(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::text_change::change(g, item.object, item.object, (Word::Color(Color::Green), Word::Color(Color::Blue)), Duration::Indefinite);
    Ok(())
}

/// A modal activated ability (CR 602.2b, 700.2), a change of its own text's Elf, an ability that makes a modal reflexive
/// one (CR 603.12), and a change of its own text's green.
static MODAL: CardDef = CardDef {
    name: "Worded Modes Maker",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        modal_ability(Cost::NONE, &MODES, "{0}: Choose one \u{2014}\n\u{2022} Elf Feast \u{2014} Create a 1/1 green Elf Warrior creature token.\n\u{2022} Search your library for a basic Forest card, put it onto the battlefield tapped, then shuffle."),
        ability(Cost::NONE, evolve, "{0}: Change the text of this artifact by replacing all instances of Elf with Goblin."),
        ability(Cost::NONE, when_you_do_choose, "{0}: When you do, choose one \u{2014} Elf Feast \u{2014} create a 1/1 green Elf Warrior creature token; or search your library for a basic Forest card, put it onto the battlefield tapped, then shuffle."),
        ability(Cost::NONE, bleach, "{0}: Change the text of this artifact by replacing all instances of green with blue."),
    ],
    delayed: &[modal_delayed_trigger(&MODES, "When you do, choose one \u{2014} Elf Feast \u{2014} create a 1/1 green Elf Warrior creature token; or search your library for a basic Forest card, put it onto the battlefield tapped, then shuffle.")],
    ..CardDef::BLANK
};

/// A game with the Modes Maker on the battlefield and `changes` made to its text, in order.
fn modal_game(changes: &[(Word, Word)]) -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &MODAL])));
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
    let maker = g.state.push_obj(Obj::new(g.cards.id_of(&MODAL), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, maker);
    for &(from, to) in changes {
        change(&mut g, maker, from, to);
    }
    (g, maker)
}

/// The modes of the first choice of modes, `indexes` of the Modes Maker's abilities activated first (`first_question`).
fn modes_shown(g: &mut Game, maker: ObjectId, indexes: &[u8]) -> (Request, Vec<String>) {
    let (r, p) = first_question(g, maker, indexes);
    assert!(matches!(r.kind, RequestKind::ChooseModes { .. }), "a choice of modes: {:?}", r.kind);
    let PromptPayload::ChooseModesPromptMessage(p) = p else { panic!("a choice of modes: {p:?}") };
    (r, p.modes)
}

const FEAST: &str = "Elf Feast \u{2014} Create a 1/1 green Elf Warrior creature token.";
const FOREST: &str = "Search your library for a basic Forest card, put it onto the battlefield tapped, then shuffle.";

/// #3851: a modal ability's choice of modes, asked as it is activated (CR 602.2b), shows each mode in the words its source
/// has (`Request::words`, CR 612.1): a creature type, a color word and a basic land type changed, the mode's name before
/// its dash never (CR 207.2c-d). With no text change in the game, nothing is looked up or captured.
#[test]
fn a_choice_of_modes_says_the_words_its_source_has() {
    let (mut g, maker) = modal_game(&[]);
    let (r, shown) = modes_shown(&mut g, maker, &[0]);
    assert!(!g.state.text_changed && r.words.is_none(), "no text change: nothing captured, nothing allocated");
    assert_eq!(shown, [FEAST, FOREST]);

    for (change, feast, forest) in [
        ((Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin)), "Elf Feast \u{2014} Create a 1/1 green Goblin Warrior creature token.", FOREST),
        ((Word::Color(Color::Green), Word::Color(Color::Blue)), "Elf Feast \u{2014} Create a 1/1 blue Elf Warrior creature token.", FOREST),
        (
            (Word::Subtype(Subtype::Forest), Word::Subtype(Subtype::Island)),
            FEAST,
            "Search your library for a basic Island card, put it onto the battlefield tapped, then shuffle.",
        ),
    ] {
        let (mut g, maker) = modal_game(&[change]);
        let (r, shown) = modes_shown(&mut g, maker, &[0]);
        assert_eq!(r.words().word(change.0), change.1, "the core captured the words of the text asking");
        assert_eq!(shown, [feast, forest]);
    }
}

/// A reflexive ability's modes are chosen as it is put on the stack, in the words of the text that made it (CR 603.12,
/// 113.7a): its maker's as that ability was put on the stack. A change made in response - the source's text changed again
/// - changes neither what it does nor what it shows.
#[test]
fn a_reflexive_choice_of_modes_keeps_the_words_its_maker_was_put_on_the_stack_with() {
    let (mut g, maker) = modal_game(&[]);
    let (r, shown) = modes_shown(&mut g, maker, &[2, 1]);
    assert_eq!(Query::words(&g, maker).subtype(Subtype::Elf), Subtype::Goblin, "the source's text changed in response");
    assert!(r.words.is_none(), "the maker's words were printed: nothing captured");
    assert_eq!(shown, [FEAST, FOREST]);

    // Already a Goblin as its maker was put on the stack, then green made blue in response.
    let (mut g, maker) = modal_game(&[(Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin))]);
    let (r, shown) = modes_shown(&mut g, maker, &[2, 3]);
    assert_eq!(Query::words(&g, maker).color(Color::Green), Color::Blue, "the source's text changed again in response");
    assert_eq!((r.words().subtype(Subtype::Elf), r.words().color(Color::Green)), (Subtype::Goblin, Color::Green));
    assert_eq!(shown, ["Elf Feast \u{2014} Create a 1/1 green Goblin Warrior creature token.", FOREST]);

    // Made blue before: its maker, and so it, says blue.
    let (mut g, maker) = modal_game(&[(Word::Color(Color::Green), Word::Color(Color::Blue))]);
    let (_, shown) = modes_shown(&mut g, maker, &[2]);
    assert_eq!(shown, ["Elf Feast \u{2014} Create a 1/1 blue Elf Warrior creature token.", FOREST]);
}
