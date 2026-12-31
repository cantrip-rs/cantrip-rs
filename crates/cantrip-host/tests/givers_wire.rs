//! Two permanents that each let one spell a turn be cast for the same alternative cost (CR 113.2c, 601.2b) cross the host
//! protocol as two options that say whose each is (`Givers`), and the answer that takes one spends that permanent's use.
use cantrip_engine::*;
use cantrip_host::{handles::HandleSpace, prompt::prompt, protocol::*};

const YOU: PlayerId = PlayerId(0);
static LAND: CardDef = CardDef { name: "Giver wire land", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> { Ok(()) }
fn yours(_: &dyn Query, asker: &Asker, _: ObjectId, player: PlayerId) -> bool { player == asker.controller }
static SPELL: CardDef =
    CardDef { name: "Giver wire spell", cost: mana("{R}"), has_cost: true, types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], nothing), ..CardDef::BLANK };
static LIMITED: CardDef = CardDef {
    name: "Giver wire limited", types: TypeSet::of(&[CardType::Enchantment]),
    spell_alternatives: &[SpellAlternative { text: "Once each turn", applies: yours, once_each_turn: true, cost: InsteadOfManaCost::Mana(ManaCost::ZERO), ..SpellAlternative::PLAIN }],
    ..CardDef::BLANK
};
static UNLIMITED: CardDef = CardDef {
    name: "Giver wire unlimited", types: TypeSet::of(&[CardType::Enchantment]),
    spell_alternatives: &[SpellAlternative { text: "Always", applies: yours, cost: InsteadOfManaCost::Mana(ManaCost::ZERO), ..SpellAlternative::PLAIN }],
    ..CardDef::BLANK
};

#[test]
fn whose_once_each_turn_cost_a_cast_pays_crosses_the_wire() {
    let cards = Box::leak(Box::new(CardTable::new([&LAND, &SPELL, &LIMITED, &UNLIMITED])));
    let mut g = Game::new(cards, &Setup { decks: vec![vec![cards.id_of(&LAND); 20]; 2], ..Default::default() });
    while !g.state.agenda.is_empty() { g.state.frame_remove(0); }
    g.state.update_turn(|t| { t.active = YOU; t.priority = YOU; t.set_step(Step::PrecombatMain); });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let mut put = |def: &'static CardDef, zone: Zone| {
        let id = g.state.push_obj(Obj::new(cards.id_of(def), YOU, zone));
        g.state.zone_push(zone, id);
        id
    };
    let [one, other, _] = [&LIMITED, &LIMITED, &UNLIMITED].map(|def| put(def, Zone::BATTLEFIELD));
    let spell = put(&SPELL, Zone::hand(YOU));
    g.state.see_statics();
    g.run();

    let mut handles = HandleSpace::new();
    let request = g.pending().unwrap().clone();
    let PromptPayload::PriorityPromptMessage(asked) = prompt(&g, &request, &mut handles).unwrap().0 else { panic!("priority") };
    let casts: Vec<_> = asked.options.iter().filter(|o| o.kind == ActionKindView::CastSpell && o.source == handles.handle(spell)).collect();
    let givers: Vec<Vec<ViewHandle>> = casts.iter().map(|o| o.givers.clone()).collect();
    let (one, two) = (handles.handle(one), handles.handle(other));
    assert_eq!(givers, [vec![], vec![one], vec![two], vec![]], "its mana cost, each limited cost's, and the one that is never used up, which it doesn't matter whose is");

    let answer = AnswerPayload::TakeActionAnswer(TakeActionAnswer::take(casts[2]));
    let engine = cantrip_host::answer::translate(&answer, &request, &handles, &g).unwrap_or_else(|_| panic!("wire translates"));
    let Answer::Act(action) = engine else { panic!("an action") };
    assert_eq!(action.paid_by.map(|by| by.object), Some(other));
}
