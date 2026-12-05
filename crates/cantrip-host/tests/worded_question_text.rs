//! #3736: a question its card words (`Question`) says what the text asking it says now (CR 612.1). The core captures the
//! words of that text as it asks (`Request::words`) - a resolving ability's own text as it was put on the stack (CR 113.7a),
//! so a text change made in response leaves the question as the ability will act - and the prompt reads the question, its
//! detail and its buttons through them. A question in a rule's own words (`Question::by_rule`) is never changed.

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

/// "{0}: You may create a 1/1 green Elf Warrior creature token.", a question in a keyword's words naming a Spirit, and a
/// text change of its own.
static MAKER: CardDef = CardDef {
    name: "Worded Question Maker",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(Cost::NONE, may_create, "{0}: You may create a 1/1 green Elf Warrior creature token."),
        ability(Cost::NONE, may_endure, "{0}: Endure 1."),
        ability(Cost::NONE, evolve, "{0}: Change the text of this artifact by replacing all instances of Elf with Goblin."),
    ],
    ..CardDef::BLANK
};

fn game() -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &MAKER])));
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
