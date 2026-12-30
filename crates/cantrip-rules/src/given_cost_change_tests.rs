//! A cost change a permanent was given as an ability (`AbilityDef::CostChange`, CR 613.1f, 601.2f): collected from what the
//! permanent has after the layers, beside the printed ones (`cast::cost`). Over test cards.

use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

const DRAGONS_COST_LESS: CostChange = cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Dragon) }>;
const GOBLINS_COST_LESS: CostChange = cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Goblin) }>;

const CREATURE: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

/// A plain creature to be given the change.
static BEAR: CardDef = CardDef { name: "Given Cost Test Bear", ..CREATURE };

/// A creature that prints "Goblin spells you cast cost {1} less to cast."
static PRINTS_ONE: CardDef = CardDef { name: "Given Cost Test Printer", cost_changes: &[GOBLINS_COST_LESS], ..CREATURE };

/// "Creatures have 'Dragon spells you cast cost {1} less to cast.'"
fn creatures(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature)
}

static GIVER: CardDef = CardDef {
    name: "Given Cost Test Giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, creatures, cantrip_mechanics::statics::grant_delayed_ability, "Creatures have \"Dragon spells you cast cost {1} less to cast.\"")],
    delayed: &[granted_cost_change(DRAGONS_COST_LESS, "Dragon spells you cast cost {1} less to cast.")],
    ..CardDef::BLANK
};

static DRAGON: CardDef = CardDef { name: "Given Cost Test Dragon", cost: mana("{4}{R}"), has_cost: true, subtypes: SubtypeSet::of(&[Subtype::Dragon]), ..CREATURE };
static GOBLIN: CardDef = CardDef { name: "Given Cost Test Goblin", subtypes: SubtypeSet::of(&[Subtype::Goblin]), ..DRAGON };

fn game() -> Game {
    game_with(0)
}

/// A game whose decks are `cards` plain creatures each.
fn game_with(cards: usize) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &PRINTS_ONE, &GIVER, &DRAGON, &GOBLIN])));
    Game::new(table, &Setup { decks: vec![vec![table.id_of(&BEAR); cards]; 2], ..Default::default() })
}

fn put(game: &mut Game, def: &'static CardDef, player: PlayerId, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), player, zone));
    let now = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = now);
    game.state.zone_push(zone, id);
    game.state.see_statics();
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// What `player` casting a `def` of {4}{R} costs.
fn total(game: &mut Game, player: PlayerId, def: &'static CardDef) -> ManaCost {
    let spell = put(game, def, player, Zone::hand(player));
    crate::cast::cost::apply_cost_changes_total(&cx(game), player, Costed::Spell(spell), def.cost, &[]).0
}

fn effect(game: &mut Game, affected: ObjectId, kind: EffectKind, words: Words) {
    let timestamp = game.state.timestamp();
    game.state.effect_push(ContinuousEffect { source: affected, controller: YOU, timestamp, affected, kind, duration: Duration::Indefinite, words });
}

fn given(game: &Game) -> EffectKind {
    EffectKind::AddAbility(AbilityRef::delayed(game.cards.id_of(&GIVER), 0))
}

/// A static ability gives it to each creature: each has one and each applies, to the spells of the one who controls that
/// creature; it goes with the giver (CR 611.3a), and with the creature that has it.
#[test]
fn each_permanent_given_a_cost_change_applies_it_for_its_controller() {
    let mut g = game();
    let first = put(&mut g, &BEAR, YOU, Zone::BATTLEFIELD);
    put(&mut g, &BEAR, YOU, Zone::BATTLEFIELD);
    put(&mut g, &BEAR, THEM, Zone::BATTLEFIELD);
    assert_eq!(total(&mut g, YOU, &DRAGON), mana("{4}{R}"), "none given");
    let giver = put(&mut g, &GIVER, THEM, Zone::BATTLEFIELD);
    assert_eq!(total(&mut g, YOU, &DRAGON), mana("{2}{R}"), "two creatures of yours");
    assert_eq!(total(&mut g, THEM, &DRAGON), mana("{3}{R}"), "one of theirs");
    assert_eq!(total(&mut g, YOU, &GOBLIN), mana("{4}{R}"), "no Dragon");
    g.state.update_obj(first, |o| o.controller = THEM);
    assert_eq!(total(&mut g, YOU, &DRAGON), mana("{3}{R}"), "one of them is theirs now");
    assert_eq!(total(&mut g, THEM, &DRAGON), mana("{2}{R}"));
    crate::ops::move_to(&mut cx(&mut g), first, Zone::graveyard(YOU));
    assert_eq!(total(&mut g, THEM, &DRAGON), mana("{3}{R}"), "the creature left");
    crate::ops::move_to(&mut cx(&mut g), giver, Zone::graveyard(THEM));
    assert_eq!(total(&mut g, YOU, &DRAGON), mana("{4}{R}"), "the giver left");
}

/// Given twice, it has it twice (CR 113.2c). What takes all its abilities takes those and the printed one; one given after that
/// it has (CR 613.7), and its printed one stays lost.
#[test]
fn losing_all_abilities_takes_those_given_before_and_not_one_given_after() {
    let mut g = game();
    let creature = put(&mut g, &PRINTS_ONE, YOU, Zone::BATTLEFIELD);
    let kind = given(&g);
    effect(&mut g, creature, kind, Words::NONE);
    effect(&mut g, creature, kind, Words::NONE);
    assert_eq!(total(&mut g, YOU, &DRAGON), mana("{2}{R}"));
    assert_eq!(total(&mut g, YOU, &GOBLIN), mana("{3}{R}"), "the printed one");
    effect(&mut g, creature, EffectKind::LoseAllAbilities, Words::NONE);
    assert_eq!(total(&mut g, YOU, &DRAGON), mana("{4}{R}"));
    assert_eq!(total(&mut g, YOU, &GOBLIN), mana("{4}{R}"));
    effect(&mut g, creature, kind, Words::NONE);
    assert_eq!(total(&mut g, YOU, &DRAGON), mana("{3}{R}"));
    assert_eq!(total(&mut g, YOU, &GOBLIN), mana("{4}{R}"), "the printed one is still lost");
}

/// The change is read in the words of the text that gave it (CR 612.3): a giver whose "Dragon" was changed to "Goblin" gives one
/// for Goblin spells; the words of the creature that has it change nothing.
#[test]
fn a_given_cost_change_reads_the_words_of_its_giver() {
    let mut g = game();
    let creature = put(&mut g, &BEAR, YOU, Zone::BATTLEFIELD);
    let giver = put(&mut g, &GIVER, YOU, Zone::BATTLEFIELD);
    let dragon_to_goblin = EffectKind::ChangeText { from: Word::Subtype(Subtype::Dragon), to: Word::Subtype(Subtype::Goblin) };
    effect(&mut g, creature, dragon_to_goblin, Words::NONE);
    assert_eq!((total(&mut g, YOU, &DRAGON), total(&mut g, YOU, &GOBLIN)), (mana("{3}{R}"), mana("{4}{R}")), "the holder's words");
    effect(&mut g, giver, dragon_to_goblin, Words::NONE);
    assert_eq!((total(&mut g, YOU, &DRAGON), total(&mut g, YOU, &GOBLIN)), (mana("{4}{R}"), mana("{3}{R}")), "the giver's words");
}

/// The client's menu row reads the total the cast pays (`cast_total`), and says it can be paid with that much and with no less
/// (`looks_payable`).
#[test]
fn the_menu_row_reads_a_given_cost_change() {
    let row = |mana_in_pool: u32, holder: PlayerId| {
        // Cards to draw as the game begins, for nobody to lose for want of one.
        let mut g = game_with(20);
        while !g.state.agenda.is_empty() {
            g.state.frame_remove(0);
        }
        g.state.update_turn(|t| {
            t.active = YOU;
            t.priority = YOU;
            t.set_step(Step::PrecombatMain);
        });
        g.state.frame_push(Frame::new(FrameKind::Priority));
        let creature = put(&mut g, &BEAR, YOU, Zone::BATTLEFIELD);
        g.state.update_obj(creature, |o| o.controller = holder);
        let giver = put(&mut g, &GIVER, THEM, Zone::BATTLEFIELD);
        let dragon = put(&mut g, &DRAGON, YOU, Zone::hand(YOU));
        g.state.add_mana(YOU, Mana::R, mana_in_pool, giver, None, ManaLasts::Step, false);
        g.run();
        let request = g.pending().cloned().expect("priority");
        let RequestKind::Priority { options } = &request.kind else { panic!("{:?}", request.kind) };
        let option = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(dragon)).expect("offered");
        let advice = crate::advice::Advice::new(&g);
        (crate::advice::cast_total(&advice, YOU, option).map(|(_, total, _)| total), crate::advice::looks_payable(&advice, YOU, option))
    };
    assert_eq!(row(4, YOU), (Some(mana("{3}{R}")), true));
    assert_eq!(row(3, YOU), (Some(mana("{3}{R}")), false));
    assert!(!row(4, THEM).1, "their creature's, which is for their spells");
}
