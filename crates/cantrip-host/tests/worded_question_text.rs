//! #3736: a question its card words (`Question`) says what the text asking it says now (CR 612.1). The core captures the
//! words of that text as it asks (`Request::words`) - a resolving ability's own text as it was put on the stack (CR 113.7a),
//! so a text change made in response leaves the question as the ability will act - and the prompt reads the question, its
//! detail and its buttons through them. A question in a rule's own words (`Question::by_rule`) is never changed. #3826: so
//! does a search's or a choice's caption (`Selection::kind`) and a target slot's label (`TargetSpec::label`).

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
