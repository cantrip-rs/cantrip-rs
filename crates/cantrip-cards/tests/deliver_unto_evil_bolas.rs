//! Deliver Unto Evil's "If you control a Bolas planeswalker, return those cards to your hand" (CR 205.3j). No planeswalker with
//! the subtype Bolas is in the engine, so test permanents stand in for one beside the printed Deliver Unto Evil: a Bolas
//! planeswalker you control returns all four cards with nobody asked, and one that an opponent controls, a planeswalker of no
//! type and a creature with the subtype each leave the choice to the opponent.

use std::sync::OnceLock;

use cantrip_api::Game as Rules;
use cantrip_engine::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// "Discard each Memnite in your hand. Put each other permanent card in your hand onto the battlefield. Add {B}{B}{B}."
fn prepare(g: &mut dyn Rules, item: &StackItem, under: PlayerId) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let memnites: Vec<(ObjectId, Zone)> = hand.iter().filter(|&&c| g.chars(c).name == "Memnite").map(|&c| (c, Zone::graveyard(item.controller))).collect();
    let probes: Vec<(ObjectId, PlayerId)> = hand.iter().filter(|&&c| STANDING.contains(&g.chars(c).name)).map(|&c| (c, under)).collect();
    g.move_together(&memnites, MoveReason::Other);
    g.put_all_onto_battlefield(&probes)?;
    g.add_mana(item.controller, Mana::B, 3);
    Ok(())
}

fn prepare_yours(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    prepare(g, item, YOU)
}

fn prepare_theirs(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    prepare(g, item, THEM)
}

static YOURS: CardDef = CardDef { name: "Probe Yours", types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], prepare_yours), ..CardDef::BLANK };
static THEIRS: CardDef = CardDef { name: "Probe Theirs", types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], prepare_theirs), ..CardDef::BLANK };

const STANDING: [&str; 3] = ["Probe Bolas", "Probe Walker", "Probe Dragon"];

static BOLAS: CardDef = CardDef {
    name: "Probe Bolas",
    types: TypeSet::of(&[CardType::Planeswalker]),
    subtypes: SubtypeSet::of(&[Subtype::Bolas]),
    loyalty: Some(3),
    ..CardDef::BLANK
};
static WALKER: CardDef = CardDef { name: "Probe Walker", types: TypeSet::of(&[CardType::Planeswalker]), loyalty: Some(3), ..CardDef::BLANK };
static DRAGON: CardDef = CardDef {
    name: "Probe Dragon",
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Bolas]),
    power: Some(1),
    toughness: Some(1),
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&YOURS, &THEIRS, &BOLAS, &WALKER, &DRAGON])))
}

/// Bot1 casts `prepare`, which puts `standing` onto the battlefield, then Deliver Unto Evil on four Memnites in its graveyard.
/// Whether Bot2 was asked for a choice, and how many Memnites are in Bot1's hand at the end.
fn deliver(prepare: &'static str, standing: &'static str) -> (bool, usize) {
    let names = |list: &[&str]| -> Vec<CardId> { list.iter().map(|n| table().find(n).unwrap_or_else(|| panic!("no card {n}"))).collect() };
    let deck = names(&[prepare, standing, "Deliver Unto Evil", "Memnite", "Memnite", "Memnite", "Memnite", "Island", "Island", "Island"]);
    let mut game = Game::new(table(), &Setup { decks: vec![deck, names(&["Island"; 10])], seed: 1, shuffle: false, opening_chooser: None, ..Default::default() });
    game.verify = true;
    let mut casts = [prepare, "Deliver Unto Evil"].into_iter().peekable();
    let mut asked = false;
    for _ in 0..200 {
        game.run();
        if casts.peek().is_none() && game.state.stack.is_empty() {
            let hand = game.state.zone(Zone::hand(YOU));
            return (asked, hand.iter().filter(|&&c| game.name(c) == "Memnite").count());
        }
        let request = game.pending().cloned().expect("a question");
        let answer = match &request.kind {
            // A sorcery waits for the main phase.
            RequestKind::Priority { options } if request.player == YOU && game.state.stack.is_empty() => {
                let castable = |name: &str| options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source.is_some_and(|c| game.name(c) == name));
                match casts.peek().and_then(|name| castable(name)) {
                    Some(option) => {
                        casts.next();
                        Answer::Act(Action::of(option))
                    }
                    None => Answer::Pass,
                }
            }
            RequestKind::Priority { .. } => Answer::Pass,
            // The mana is in the pool already: spend it, then confirm.
            RequestKind::PayCosts { options, .. } => {
                let kind = |kind| options.iter().find(|o| o.kind == kind);
                Answer::Act(Action::of(kind(ActionKind::AssignMana).or(kind(ActionKind::ConfirmCasting)).expect("a payment that can proceed")))
            }
            RequestKind::ChooseTarget { candidates, .. } => {
                let memnites: Vec<Target> = candidates.iter().copied().filter(|&t| matches!(t, Target::Object(c) if game.name(c) == "Memnite")).collect();
                assert_eq!(memnites.len(), 4);
                Answer::Targets(memnites)
            }
            _ if request.player == THEM => {
                asked = true;
                Answer::Cards(first_choices(&game, &request).into_iter().take(2).collect())
            }
            other => panic!("unexpected question {other:?}"),
        };
        game.answer(request.id, request.player, answer).unwrap();
    }
    panic!("the game went on too long");
}

#[test]
fn a_bolas_planeswalker_you_control_returns_all_four_cards() {
    assert_eq!(deliver("Probe Yours", "Probe Bolas"), (false, 4));
}

#[test]
fn without_one_the_opponent_leaves_two_cards_in_the_graveyard() {
    assert_eq!(deliver("Probe Theirs", "Probe Bolas"), (true, 2), "a Bolas planeswalker an opponent controls");
    assert_eq!(deliver("Probe Yours", "Probe Walker"), (true, 2), "a planeswalker that is no Bolas");
    assert_eq!(deliver("Probe Yours", "Probe Dragon"), (true, 2), "a creature with the subtype, that is no planeswalker");
}
