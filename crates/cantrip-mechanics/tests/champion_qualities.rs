//! What each champion ability (CR 702.72a) lets its controller exile, over test cards: one creature of every type a quality
//! names, and a kindred enchantment that is a Goblin.

use cantrip_api::*;
use cantrip_mechanics::champion;
use cantrip_rules::{Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Champion Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static KINDRED: CardDef = CardDef {
    name: "Kindred",
    types: TypeSet::of(&[CardType::Kindred, CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Goblin]),
    ..CardDef::BLANK
};

fn creature(name: &'static str, subtypes: &[Subtype]) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Creature]), subtypes: SubtypeSet::of(subtypes), power: Some(1), toughness: Some(1), ..CardDef::BLANK }
}

/// The names of what may be exiled as a creature with `ability` enters, with a creature of each kind and a Kindred
/// beside it, and as many of the other player's.
fn offered(ability: AbilityDef) -> Vec<&'static str> {
    let kinds = [
        ("Elemental", Subtype::Elemental),
        ("Faerie", Subtype::Faerie),
        ("Merfolk", Subtype::Merfolk),
        ("Goblin", Subtype::Goblin),
        ("Kithkin", Subtype::Kithkin),
        ("Elf", Subtype::Elf),
        ("Shaman", Subtype::Shaman),
        ("Treefolk", Subtype::Treefolk),
        ("Warrior", Subtype::Warrior),
    ];
    let every: Vec<Subtype> = kinds.iter().map(|&(_, subtype)| subtype).collect();
    // The champion is every one of these types itself: "another" leaves it out.
    let entering: &'static CardDef = Box::leak(Box::new(CardDef { abilities: Box::leak(Box::new([ability])), ..creature("Champion", &every) }));
    let mut defs: Vec<&'static CardDef> = vec![&FILLER, &KINDRED, entering];
    defs.extend(kinds.iter().map(|&(name, subtype)| &*Box::leak(Box::new(creature(name, &[subtype])))));
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new(defs.clone())));
    let deck = || vec![cards.id_of(&FILLER); 20];
    let mut g = RulesGame::new(cards, &Setup { decks: vec![deck(), deck()], ..Default::default() });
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
    let mut put = |def, player, zone| {
        let id = g.state.push_obj(Obj::new(cards.id_of(def), player, zone));
        g.state.zone_push(zone, id);
        id
    };
    for def in defs.iter().filter(|def| !std::ptr::eq(**def, entering)) {
        put(def, YOU, Zone::BATTLEFIELD);
        put(def, THEM, Zone::BATTLEFIELD);
    }
    let card = put(entering, YOU, Zone::hand(YOU));
    assert!(resolving_item(&g.state).is_none(), "nothing resolves yet");
    for _ in 0..20 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let reply = match &r.kind {
            RequestKind::Priority { options } => match options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)) {
                Some(cast) => Answer::Act(Action::of(cast)),
                None => {
                    assert!(resolving_item(&g.state).is_none(), "an item waiting on the stack is not resolving");
                    Answer::Pass
                }
            },
            RequestKind::PayCosts { options, .. } => {
                Answer::Act(Action::of(options.iter().find(|o| o.kind == ActionKind::ConfirmCasting).expect("it costs nothing")))
            }
            RequestKind::May { .. } => Answer::Yes,
            RequestKind::ChooseCards { cards: from, .. } => {
                let item = resolving_item(&g.state).expect("the ability asks as it resolves");
                assert!(item.kind == StackKind::Triggered && g.state.obj(item.object).card == cards.id_of(entering));
                assert!(from.iter().all(|&id| g.state.obj(id).owner == YOU), "only what you control");
                let mut names: Vec<&'static str> = from.iter().map(|&id| cards.get(g.state.obj(id).card).name).collect();
                names.sort_unstable();
                return names;
            }
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(r.id, r.player, reply).expect("a legal answer");
    }
    panic!("nothing was asked");
}

#[test]
fn each_quality_offers_the_permanents_it_names() {
    assert_eq!(offered(champion::A_CREATURE), ["Elemental", "Elf", "Faerie", "Goblin", "Kithkin", "Merfolk", "Shaman", "Treefolk", "Warrior"]);
    assert_eq!(offered(champion::AN_ELEMENTAL), ["Elemental"]);
    assert_eq!(offered(champion::A_FAERIE), ["Faerie"]);
    assert_eq!(offered(champion::A_MERFOLK), ["Merfolk"]);
    assert_eq!(offered(champion::A_GOBLIN), ["Goblin", "Kindred"]);
    assert_eq!(offered(champion::A_KITHKIN), ["Kithkin"]);
    assert_eq!(offered(champion::AN_ELF), ["Elf"]);
    assert_eq!(offered(champion::A_GOBLIN_OR_SHAMAN), ["Goblin", "Kindred", "Shaman"]);
    assert_eq!(offered(champion::A_TREEFOLK_OR_WARRIOR), ["Treefolk", "Warrior"]);
}
