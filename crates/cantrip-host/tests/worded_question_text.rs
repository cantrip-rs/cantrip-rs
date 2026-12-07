//! #3736: a question its card words (`Question`) says what the text asking it says now (CR 612.1). The core captures the
//! words of that text as it asks (`Request::words`) - a resolving ability's own text as it was put on the stack (CR 113.7a),
//! so a text change made in response leaves the question as the ability will act - and the prompt reads the question, its
//! detail and its buttons through them. A question in a rule's own words (`Question::by_rule`) is never changed. #3826: so
//! does a search's or a choice's caption (`Selection::kind`) and a target slot's label (`TargetSpec::label`). #3846: so do
//! the permanents an attack costs (`AttackPayment::one`, `many`) and a replacement effect's hint (`ReplacementDef::hint`),
//! each in the words of the text it comes from. #3851: so does each mode of a choice of modes (`Label::Mode`). #3852: so
//! does a slot of a spell or ability whose target changes (`Label::TargetSlot`), in that spell's or ability's words. #3853:
//! and the log of an option chosen in turn (`ChoiceMade::Option`), in the words it was offered in.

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

/// "Search your library for an Elf card", judged by a rule that reads the type through the words of the text asking
/// (`select::subtype_card`, CR 612.2) rather than a caption alone.
fn search_an_elf_card(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    static ELF_CARD: [Part; 1] = [cantrip_mechanics::select::subtype_card(Subtype::Elf)];
    cantrip_mechanics::library::find_to_hand(g, item.controller, item.object, Selection::of(Count::UpTo(1), &ELF_CARD), false)?;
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
        ability(Cost::NONE, search_an_elf_card, "{0}: Search your library for an Elf card, put it into your hand, then shuffle."),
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

static ELF: CardDef = CardDef { name: "Worded Question Elf", types: TypeSet::of(&[CardType::Creature]), subtypes: SubtypeSet::of(&[Subtype::Elf]), ..CardDef::BLANK };
static GOBLIN: CardDef = CardDef { name: "Worded Question Goblin", types: TypeSet::of(&[CardType::Creature]), subtypes: SubtypeSet::of(&[Subtype::Goblin]), ..CardDef::BLANK };

fn game() -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &MAKER, &CHANGER, &ELF, &GOBLIN])));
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

/// #3912: a search's rule judges the cards in the words of the text asking it, as the core captured them (CR 612.2) - a
/// resolving ability's as it was put on the stack (CR 113.7a) - wherever it is judged: the cards offered
/// (`first_choices`, `selection_verdict`, the client's check) and the answer (`check_answer`), not the source's text now.
/// Changed in response, the Maker's ability still finds an Elf card and refuses a Goblin card; changed before it was put on
/// the stack, it finds a Goblin card and refuses the Elf.
#[test]
fn a_searchs_rule_judges_the_cards_in_the_words_its_ability_was_put_on_the_stack_with() {
    for before in [false, true] {
        let (mut g, maker) = game();
        let mut card = |def: &'static CardDef| {
            let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::library(YOU)));
            g.state.zone_push(Zone::library(YOU), id);
            id
        };
        let (elf, goblin) = (card(&ELF), card(&GOBLIN));
        if before {
            elf_to_goblin(&mut g, maker);
        }
        let (r, _) = first_question(&mut g, maker, if before { &[7] } else { &[7, 2] });
        assert!(matches!(r.kind, RequestKind::SearchLibrary { .. }), "{r:?}");
        assert_eq!(Query::words(&g, maker).subtype(Subtype::Elf), Subtype::Goblin, "the Maker's text says Goblin now");
        let (wanted, other) = if before { (goblin, elf) } else { (elf, goblin) };
        assert_eq!(first_choices(&g, &r), vec![wanted], "before {before}");
        assert!(selection_verdict(&g, &r, &[wanted]).is_some_and(|(_, v)| v.complete));
        assert!(!selection_verdict(&g, &r, &[other]).is_some_and(|(_, v)| v.complete));
        assert!(check_answer(&g, &r, &Answer::Cards(vec![other])).is_err(), "before {before}");
        g.answer(r.id, r.player, Answer::Cards(vec![wanted])).expect("the card the ability's words name");
        g.run();
        let found = if before { GOBLIN.name } else { ELF.name };
        assert!(g.state.zone(Zone::hand(YOU)).iter().any(|&id| g.cards.get(g.state.obj(id).card).name == found), "{found} found");
    }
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

/// Two instances of "target" (CR 115.3), each labelled in words its card's text has.
static SLOTS: [TargetSpec; 2] = [
    cantrip_mechanics::targets::CREATURE.labelled("Creature the green Elf blesses"),
    cantrip_mechanics::targets::CREATURE.labelled("Creature the green Elf curses"),
];

/// Green becomes blue in the text of the spell on the stack (Sleight of Mind's effect, CR 612.1).
fn bleach_the_spell(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let spell = g.state().stack.iter().find(|i| i.kind == StackKind::Spell).expect("a spell").object;
    cantrip_mechanics::text_change::change(g, item.object, spell, (Word::Color(Color::Green), Word::Color(Color::Blue)), Duration::Indefinite);
    Ok(())
}

/// "{0}: Target creature the green Elf blesses and target creature the green Elf curses.", a change of its own text's Elf,
/// and a change of the spell's green.
static BLESSER: CardDef = CardDef {
    name: "Worded Slot Blesser",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(Cost::NONE, nothing, "{0}: Target creature the green Elf blesses and target creature the green Elf curses.").targets(&SLOTS),
        ability(Cost::NONE, evolve, "{0}: Change the text of this artifact by replacing all instances of Elf with Goblin."),
        ability(Cost::NONE, bleach_the_spell, "{0}: Change the text of the spell on the stack by replacing all instances of green with blue."),
    ],
    ..CardDef::BLANK
};

/// "Target creature the green Elf blesses and target creature the green Elf curses.", an instant for {0}.
static BLESSING: CardDef = CardDef {
    name: "Worded Slot Blessing",
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&SLOTS, nothing),
    ..CardDef::BLANK
};

static BEAR: CardDef = CardDef { name: "Worded Slot Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

fn redirect(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_a_target_to(item.target(0), item.object, item.controller)
}

/// "{0}: Change a target of target spell or ability to this creature." (Spellskite's, CR 115.7b)
static SKITE: CardDef = CardDef {
    name: "Worded Slot Skite",
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(0),
    toughness: Some(4),
    abilities: &[ability(Cost::NONE, redirect, "{0}: Change a target of target spell or ability to this creature.").targets(&[cantrip_mechanics::targets::SPELL_OR_ABILITY])],
    ..CardDef::BLANK
};

/// A game with the Blesser, a Bear and the Skite on the battlefield and the Blessing in hand: the four.
fn slot_game() -> (Game, [ObjectId; 4]) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BLESSER, &BLESSING, &BEAR, &SKITE])));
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
    let mut put = |def: &'static CardDef, zone: Zone| {
        let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, zone));
        g.state.zone_push(zone, id);
        id
    };
    let blesser = put(&BLESSER, Zone::BATTLEFIELD);
    let bear = put(&BEAR, Zone::BATTLEFIELD);
    let skite = put(&SKITE, Zone::BATTLEFIELD);
    let blessing = put(&BLESSING, Zone::hand(YOU));
    (g, [blesser, bear, skite, blessing])
}

/// Takes `acts` in order - each `(object, ability, n)`, taken with `n` spells and abilities on the stack, any ability of the
/// object for `u8::MAX` (a cast) - passing otherwise; each slot of the Blesser's ability or the Blessing takes the Bear, and
/// the Skite's the one spell or ability on the stack. Until the choice of which target changes to the Skite: the request and
/// the slots it shows.
fn slots_shown(g: &mut Game, bear: ObjectId, acts: &[(ObjectId, u8, usize)]) -> (Request, Vec<String>) {
    let mut acts = acts.iter().peekable();
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { options } if r.player == YOU => match acts.peek() {
                Some(&&(object, index, n)) if n == g.state.stack.len() => {
                    acts.next();
                    let option = options.iter().find(|o| o.source == Some(object) && (o.index == index || index == u8::MAX)).expect("offered");
                    // A single target chosen with the action: the Skite's, the one spell or ability it can target.
                    Answer::Act(Action { targets: option.target_candidates.first().copied().into_iter().collect(), ..Action::of(option) })
                }
                None if g.state.stack.is_empty() => panic!("nothing left to do and no question"),
                _ => Answer::Pass,
            },
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::ChooseTarget { candidates, .. } if candidates.contains(&Target::Object(bear)) => Answer::Targets(vec![Target::Object(bear)]),
            RequestKind::ChooseModes { .. } => {
                let PromptPayload::ChooseModesPromptMessage(p) = prompt(g, &r, &mut HandleSpace::new()).expect("a prompt").0 else { panic!("a choice of modes") };
                return (r, p.modes);
            }
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
}

/// "Each player chooses in turn: sacrifice an Elf, or discard a green card" (CR 101.4): each choice told to every player as
/// it is made (CR 101.4b).
fn each_player_chooses_an_option(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let card = item.ability.card;
    cantrip_mechanics::players::each_in_turn(g, &players, |g, player| {
        cantrip_mechanics::choose::one_of(g, player, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)]).map(drop)
    })
}

/// "{0}: Each player chooses in turn: sacrifice an Elf, or discard a green card." (the choice only).
static OPTIONS: CardDef = CardDef {
    name: "Worded Option Asker",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(Cost::NONE, each_player_chooses_an_option, "{0}: Each player chooses in turn: sacrifice an Elf, or discard a green card.")],
    labels: &["Sacrifice an Elf", "Discard a green card"],
    ..CardDef::BLANK
};

/// The Option Asker's ability activated and resolved, under `changes` to its text, you choosing `yours` and the other player
/// `theirs`: the game, the records of the choices and what the log says each player chose.
fn options_told(changes: &[(Word, Word)], yours: u8, theirs: u8) -> (Game, Vec<ChoiceMade>, Vec<(PlayerId, Vec<String>)>) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &OPTIONS])));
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
    let asker = g.state.push_obj(Obj::new(g.cards.id_of(&OPTIONS), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, asker);
    for &(from, to) in changes {
        change(&mut g, asker, from, to);
    }
    let (mut activated, mut answers) = (false, vec![yours, theirs].into_iter());
    loop {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { options } if r.player == YOU && !activated => {
                activated = true;
                Answer::Act(Action::of(options.iter().find(|o| o.source == Some(asker) && o.index == 0).expect("offered")))
            }
            RequestKind::Priority { .. } if activated && g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::ChooseModes { .. } => Answer::Modes(vec![answers.next().expect("two choices")]),
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
    let records: Vec<ChoiceMade> = g.history().all().iter().filter_map(|r| match r.event {
        Event::Chose { choice, .. } => Some(choice),
        _ => None,
    }).collect();
    let told = told_options(&g);
    (g, records, told)
}

/// What the log says each player chose (`Proto::Chose`), as every seat is told it.
fn told_options(g: &Game) -> Vec<(PlayerId, Vec<String>)> {
    let mut tracker = cantrip_host::events::Tracker::new(g);
    tracker.collect(g, g.history().all(), 0).into_iter().filter_map(|p| match p {
        cantrip_host::events::Proto::Chose { player, options, .. } => Some((player, options)),
        _ => None,
    }).collect()
}

/// #3853: an option a player chooses in turn (CR 101.4b) is logged in the words they were asked it in (CR 612.1), kept in the
/// record of the choice (`ChoiceMade::Option`'s `WordsKey`) as they were then: a creature type's change and a color word's,
/// and the same text however the source's text changes after. With no text change, the record keeps printed words.
#[test]
fn an_option_chosen_in_turn_is_told_in_the_words_it_was_offered_in() {
    let (_, records, told) = options_told(&[], 0, 1);
    assert!(records.iter().all(|c| matches!(c, ChoiceMade::Option(_, _, WordsKey::PRINTED))), "printed: {records:?}");
    assert_eq!(told, [(YOU, vec!["Sacrifice an Elf".to_string()]), (PlayerId(1), vec!["Discard a green card".to_string()])]);

    let (mut g, records, told) = options_told(&[(Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin))], 0, 0);
    let ChoiceMade::Option(_, _, key) = records[0] else { panic!("an option: {records:?}") };
    assert_eq!(key.words().subtype(Subtype::Elf), Subtype::Goblin, "the record keeps the words it was offered in");
    assert_eq!(told, [(YOU, vec!["Sacrifice a Goblin".to_string()]), (PlayerId(1), vec!["Sacrifice a Goblin".to_string()])]);
    // Its source's text changed again since: the log still says what the players chose by.
    let asker = g.state.battlefield().iter().copied().find(|&id| g.chars(id).name == OPTIONS.name).expect("the Asker");
    change(&mut g, asker, Word::Subtype(Subtype::Goblin), Word::Subtype(Subtype::Zombie));
    assert_eq!(Query::words(&g, asker).subtype(Subtype::Elf), Subtype::Zombie);
    assert_eq!(told_options(&g), told);

    let (_, _, told) = options_told(&[(Word::Color(Color::Green), Word::Color(Color::Blue))], 1, 0);
    assert_eq!(told, [(YOU, vec!["Discard a blue card".to_string()]), (PlayerId(1), vec!["Sacrifice an Elf".to_string()])]);
}

/// The words each slot of a choice of which target changes carries.
fn slot_words(r: &Request) -> Vec<Words> {
    let RequestKind::ChooseModes { modes, .. } = &r.kind else { panic!("a choice of modes") };
    modes.iter().map(|l| match *l {
        Label::TargetSlot(_, _, _, words) => words,
        ref other => panic!("a slot: {other:?}"),
    }).collect()
}

/// #3852: where a change of a target asks which of two instances of "target" holding the same creature changes (CR 115.7b,
/// Spellskite), each is named by its slot's text in the words of the spell or ability whose target it is (CR 612.1): an
/// ability's as it was put on the stack (CR 113.7a), a spell's its own now - never the words of the question's source, the
/// creature the target changes to. With no text change in the game, nothing is looked up or captured.
#[test]
fn a_slot_of_a_retargeted_spell_or_ability_says_the_words_it_has() {
    const BLESSES: &str = "Creature the green Elf blesses: Worded Slot Bear";
    const CURSES: &str = "Creature the green Elf curses: Worded Slot Bear";
    let (mut g, [blesser, bear, skite, _]) = slot_game();
    let (r, shown) = slots_shown(&mut g, bear, &[(blesser, 0, 0), (skite, 0, 1)]);
    assert!(!g.state.text_changed && r.words.is_none(), "no text change: nothing captured");
    assert_eq!(slot_words(&r), [Words::NONE, Words::NONE]);
    assert_eq!(shown, [BLESSES, CURSES]);

    // A creature type changed in the ability's source before it was put on the stack: its words, never the Skite's.
    let (mut g, [blesser, bear, skite, _]) = slot_game();
    change(&mut g, blesser, Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin));
    change(&mut g, skite, Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Zombie));
    let (r, shown) = slots_shown(&mut g, bear, &[(blesser, 0, 0), (skite, 0, 1)]);
    assert!(r.words.is_none(), "the question's own source words nothing");
    assert_eq!(slot_words(&r)[0].subtype(Subtype::Elf), Subtype::Goblin, "the core captured the ability's words");
    assert_eq!(shown, ["Creature the green Goblin blesses: Worded Slot Bear", "Creature the green Goblin curses: Worded Slot Bear"]);

    // Changed in response, after the ability was put on the stack: the ability keeps the words it was put there with.
    let (mut g, [blesser, bear, skite, _]) = slot_game();
    let (r, shown) = slots_shown(&mut g, bear, &[(blesser, 0, 0), (blesser, 1, 1), (skite, 0, 1)]);
    assert_eq!(Query::words(&g, blesser).subtype(Subtype::Elf), Subtype::Goblin, "the source's text changed in response");
    assert_eq!(slot_words(&r), [Words::NONE, Words::NONE], "printed: nothing captured");
    assert_eq!(shown, [BLESSES, CURSES]);

    // A spell whose color word changed on the stack (Sleight of Mind's effect): its own words now.
    let (mut g, [blesser, bear, skite, blessing]) = slot_game();
    let (r, shown) = slots_shown(&mut g, bear, &[(blessing, u8::MAX, 0), (blesser, 2, 1), (skite, 0, 1)]);
    assert_eq!(slot_words(&r)[0].color(Color::Green), Color::Blue, "the core captured the spell's words");
    assert_eq!(shown, ["Creature the blue Elf blesses: Worded Slot Bear", "Creature the blue Elf curses: Worded Slot Bear"]);
}
