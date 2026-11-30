//! CR 613.6, 613.7b, 613.8b: the continuous effects one instruction begins from one source are one effect, and an
//! instruction that ends (`end_sentence`) ends it: the next sentence's effect is another, at a later timestamp, and an effect
//! that depends on the first applies between the two (`Game::effect_scope`).
use crate::{Cx, Game, Setup};
use cantrip_api::Game as Rules;
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);

fn creatures(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Creature)
}

fn add_merfolk(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
    c.subtypes = c.subtypes.with(Subtype::Merfolk);
}

/// Arcane Adaptation's shape, naming Merfolk: "creatures are Merfolk in addition to their other types".
static ADAPTER: CardDef = CardDef {
    name: "Effect scope adapter",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Type, creatures, add_merfolk, "")],
    ..CardDef::BLANK
};

static RELIC: CardDef = CardDef { name: "Effect scope relic", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

fn game() -> Game {
    let cards = Box::leak(Box::new(CardTable::new([&ADAPTER, &RELIC])));
    let mut g = Game::new(cards, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    for i in 0..2 {
        g.state.update_player(PlayerId(i), |p| p.drew_from_empty = false);
    }
    g
}

fn put(g: &mut Game, def: &'static CardDef) -> ObjectId {
    let o = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(o, |obj| obj.timestamp = timestamp);
    g.state.zone_push(Zone::BATTLEFIELD, o);
    g.state.see_statics();
    o
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: vec![], damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// The relic's subtypes once one instruction makes it a creature and sets its creature type to Elk, with a sentence ending
/// between the two when `two_sentences`, under an earlier "creatures are Merfolk".
fn relic_after(two_sentences: bool) -> (Chars, Vec<u32>) {
    let mut g = game();
    let adapter = put(&mut g, &ADAPTER);
    let relic = put(&mut g, &RELIC);
    {
        let mut c = cx(&mut g);
        let _ = Rules::one_instruction(&mut c, &mut |g| {
            g.add_effect(adapter, relic, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::Indefinite);
            if two_sentences {
                g.end_sentence();
            }
            g.add_effect(adapter, relic, EffectKind::SetCreatureType(Subtype::Elk), Duration::Indefinite);
            Ok(())
        });
    }
    let stamps = g.state.effects.iter().filter(|e| e.affected == relic).map(|e| e.timestamp).collect();
    (crate::layers::chars(g.cards, &g.state, &g.log, relic), stamps)
}

/// One sentence, "becomes an Elk creature": one effect, at one timestamp, which the Merfolk effect depends on and waits for
/// whole (CR 613.8b): an Elk Merfolk.
#[test]
fn one_instructions_effects_are_one_effect() {
    let (relic, stamps) = relic_after(false);
    assert_eq!(stamps.len(), 2);
    assert_eq!(stamps[0], stamps[1]);
    assert!(relic.is(CardType::Creature));
    assert_eq!(relic.subtypes, SubtypeSet::of(&[Subtype::Elk, Subtype::Merfolk]));
}

/// One instruction over two objects, each named as its own effect's source ("each artifact you control becomes an Elk
/// creature"), under an earlier "creatures are Merfolk": every change is made at one time (CR 613.7b), and each object's
/// changes are one effect the Merfolk effect waits for whole (CR 613.6, 613.8b) - both are Elk Merfolk, the second as well
/// as the first.
#[test]
fn one_instructions_effects_from_several_sources_are_made_at_one_time() {
    let mut g = game();
    let _adapter = put(&mut g, &ADAPTER);
    let relics = [put(&mut g, &RELIC), put(&mut g, &RELIC)];
    {
        let mut c = cx(&mut g);
        let _ = Rules::one_instruction(&mut c, &mut |g| {
            for &relic in &relics {
                g.add_effect(relic, relic, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::Indefinite);
                g.add_effect(relic, relic, EffectKind::SetCreatureType(Subtype::Elk), Duration::Indefinite);
            }
            Ok(())
        });
    }
    let stamps: Vec<u32> = g.state.effects.iter().map(|e| e.timestamp).collect();
    assert_eq!(stamps.len(), 4);
    assert!(stamps.iter().all(|&t| t == stamps[0]), "{stamps:?}");
    for relic in relics {
        let chars = crate::layers::chars(g.cards, &g.state, &g.log, relic);
        assert!(chars.is(CardType::Creature));
        assert_eq!(chars.subtypes, SubtypeSet::of(&[Subtype::Elk, Subtype::Merfolk]));
    }
}

/// A mana ability activated within an instruction (paying a cost the resolving ability asks for, CR 605.3a) is another
/// ability: what it makes is an effect of its own, at a timestamp of its own (CR 613.7b), not a part of the instruction's.
#[test]
fn a_mana_abilitys_effect_within_an_instruction_is_its_own() {
    let mut g = game();
    let adapter = put(&mut g, &ADAPTER);
    let relic = put(&mut g, &RELIC);
    let other = put(&mut g, &RELIC);
    {
        let mut c = cx(&mut g);
        c.instruction(
            |c| {
                Rules::add_effect(c, adapter, relic, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::Indefinite);
                c.with_mana_interval(other, |c| {
                    Rules::add_effect(c, other, relic, EffectKind::AddSubtype(Subtype::Goblin), Duration::Indefinite);
                });
                Rules::add_effect(c, adapter, relic, EffectKind::SetCreatureType(Subtype::Elk), Duration::Indefinite);
            },
            |_| true,
        );
    }
    let stamps: Vec<(ObjectId, u32)> = g.state.effects.iter().map(|e| (e.source, e.timestamp)).collect();
    assert_eq!(stamps.len(), 3);
    assert_eq!(stamps[0].1, stamps[2].1, "{stamps:?}");
    assert!(stamps[1].1 > stamps[0].1, "{stamps:?}");
}

/// Two sentences, "it becomes a creature. Its creature type becomes Elk", within one instruction the engine holds open: two
/// effects, the second later (CR 613.7b). The Merfolk effect depends on the first, applies just after it and before the
/// later Elk effect (CR 613.8b), which then sets the creature type to Elk alone.
#[test]
fn a_sentences_end_ends_the_effect_within_an_instruction() {
    let (relic, stamps) = relic_after(true);
    assert_eq!(stamps.len(), 2);
    assert!(stamps[0] < stamps[1]);
    assert!(relic.is(CardType::Creature));
    assert_eq!(relic.subtypes, SubtypeSet::of(&[Subtype::Elk]));
}
