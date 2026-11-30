//! Abilities of a card in the command zone (CR 113.6, 113.6b): a commander there has only the abilities that say they
//! function there (eminence: "if [this] is in the command zone or on the battlefield"), and its other abilities, which
//! function on the battlefield, do nothing there. Over test cards.

use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn another_dies(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. } if *old != source && from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) => Fired::PLAIN,
        _ => None,
    }
}

fn gain_two(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 2);
    Ok(())
}

/// "If [this] is in the command zone or on the battlefield" (eminence's intervening "if", CR 603.4).
fn in_command_zone_or_on_battlefield(q: &dyn Query, asker: &Asker) -> bool {
    let zone = q.state().obj(asker.source).zone;
    is_live(q, asker.source) && (zone.is(ZoneKind::Command) || zone.is(ZoneKind::Battlefield))
}

const COMMAND_OR_BATTLEFIELD: ZoneKinds = ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield]);

/// Eminence: "Whenever another creature dies, if this is in the command zone or on the battlefield, you gain 2 life."
static EMINENT: CardDef = CardDef {
    name: "Command Zone Eminent",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    abilities: &[triggered(when(EventMask::ZONE_CHANGE, another_dies).functions_in(COMMAND_OR_BATTLEFIELD), gain_two, "Whenever another creature dies, if this is in the command zone or on the battlefield, you gain 2 life.")
        .condition(in_command_zone_or_on_battlefield)],
    ..CardDef::BLANK
};

/// The same ability of the command zone alone (Oloro's kind).
static COMMAND_ONLY: CardDef = CardDef {
    name: "Command Zone Only",
    abilities: &[triggered(when(EventMask::ZONE_CHANGE, another_dies).functions_in(ZoneKinds::of(&[ZoneKind::Command])), gain_two, "Whenever another creature dies, if this is in the command zone, you gain 2 life.")],
    ..EMINENT
};

/// "Whenever another creature dies, you gain 2 life": of the battlefield alone (CR 113.6).
static WATCHER: CardDef = CardDef {
    name: "Command Zone Watcher",
    abilities: &[triggered(when(EventMask::ZONE_CHANGE, another_dies), gain_two, "Whenever another creature dies, you gain 2 life.")],
    ..EMINENT
};

fn creature(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Creature)
}
fn plus_one(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
    c.power = c.power.map(|p| p + 1);
    c.toughness = c.toughness.map(|t| t + 1);
}

/// "Creatures get +1/+1": a static ability of the battlefield alone (CR 113.6).
static ANTHEM: CardDef = CardDef {
    name: "Command Zone Anthem",
    abilities: &[],
    statics: &[static_ability(Layer::PtModify, creature, plus_one, "Creatures get +1/+1.")],
    ..EMINENT
};

/// "As long as this is in the command zone, creatures get +1/+1" (`StaticDef::from`, CR 113.6b).
static COMMAND_ANTHEM: CardDef = CardDef {
    name: "Command Zone Command Anthem",
    abilities: &[],
    statics: &[static_ability(Layer::PtModify, creature, plus_one, "As long as this is in the command zone, creatures get +1/+1.").from(ZoneKind::Command)],
    ..EMINENT
};

static BEAR: CardDef = CardDef { name: "Command Zone Bear", abilities: &[], ..EMINENT };

fn table() -> &'static CardTable {
    Box::leak(Box::new(CardTable::new([&EMINENT, &COMMAND_ONLY, &WATCHER, &ANTHEM, &COMMAND_ANTHEM, &STATE_WATCHER, &UNBOUNDED, &BEAR])))
}

/// A Commander game with `def` the commander of `owner`, in the command zone.
fn setup(def: &'static CardDef, owner: PlayerId) -> (Game, ObjectId) {
    let cards = table();
    let mut commanders = vec![Vec::new(), Vec::new()];
    commanders[owner.0 as usize].push(cards.id_of(def));
    let game = Game::new(cards, &Setup { decks: vec![Vec::new(), Vec::new()], commander: true, commanders, ..Default::default() });
    let commander = game.state.zone(Zone::COMMAND)[0];
    (game, commander)
}

fn put(game: &mut Game, def: &'static CardDef, player: PlayerId, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), player, zone));
    game.state.zone_push(zone, id);
    game.state.see_statics();
    id
}

fn dies(game: &mut Game, bear: ObjectId) {
    let owner = game.state.obj(bear).owner;
    crate::ops::move_to(&mut cx(game), bear, Zone::graveyard(owner));
}

/// An eminence trigger functions in the command zone (CR 113.6b).
#[test]
fn an_ability_that_functions_in_the_command_zone_triggers_there() {
    let (mut game, commander) = setup(&EMINENT, YOU);
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    dies(&mut game, bear);
    assert!(game.state.triggers.iter().any(|t| t.source == commander && t.controller == YOU));
}

/// One of the command zone alone triggers there, and not on the battlefield.
#[test]
fn an_ability_of_the_command_zone_alone_triggers_nowhere_else() {
    let (mut game, commander) = setup(&COMMAND_ONLY, YOU);
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    dies(&mut game, bear);
    assert!(game.state.triggers.iter().any(|t| t.source == commander));
    game.state.triggers.clear();
    let on_battlefield = put(&mut game, &COMMAND_ONLY, YOU, Zone::BATTLEFIELD);
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    dies(&mut game, bear);
    assert!(!game.state.triggers.iter().any(|t| t.source == on_battlefield), "it doesn't function on the battlefield");
}

/// A commander's ability that functions on the battlefield alone does nothing from the command zone (CR 113.6).
#[test]
fn a_battlefield_ability_does_not_trigger_from_the_command_zone() {
    let (mut game, commander) = setup(&WATCHER, YOU);
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    dies(&mut game, bear);
    assert!(!game.state.triggers.iter().any(|t| t.source == commander));
}

/// Nor does an eminence card's ability function in a zone it doesn't name: its graveyard, its hand.
#[test]
fn an_eminence_ability_does_not_trigger_from_other_zones() {
    let (mut game, _) = setup(&BEAR, YOU);
    let in_graveyard = put(&mut game, &EMINENT, YOU, Zone::graveyard(YOU));
    let in_hand = put(&mut game, &EMINENT, YOU, Zone::hand(YOU));
    let in_exile = put(&mut game, &EMINENT, YOU, Zone::exile(YOU));
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    dies(&mut game, bear);
    assert!(!game.state.triggers.iter().any(|t| [in_graveyard, in_hand, in_exile].contains(&t.source)));
}

/// A card in the command zone is controlled by no one (CR 109.4); its ability that triggers there is controlled by the
/// card's owner, who "you" is.
#[test]
fn a_command_zone_trigger_is_controlled_by_the_cards_owner() {
    let (mut game, commander) = setup(&EMINENT, THEM);
    game.state.update_obj(commander, |o| o.controller = YOU);
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    dies(&mut game, bear);
    let trigger = game.state.triggers.iter().find(|t| t.source == commander).expect("it triggers");
    assert_eq!(trigger.controller, THEM);
}

/// The intervening "if" is asked again as the ability resolves (CR 603.4): with the card gone from the command zone (a new
/// object elsewhere, CR 400.7), the ability does nothing. (A card that is no commander, so its move asks nothing.)
#[test]
fn the_intervening_if_is_asked_again_as_it_resolves() {
    let (mut game, _) = setup(&BEAR, THEM);
    let commander = put(&mut game, &EMINENT, YOU, Zone::COMMAND);
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    dies(&mut game, bear);
    let trigger = *game.state.triggers.iter().find(|t| t.source == commander).expect("it triggers");
    let item = crate::actions::stack_item(StackKind::Triggered, commander, trigger.ability, trigger.controller, &[]);
    assert!(crate::settle::still_holds(&cx(&mut game), &item));
    crate::ops::move_to(&mut cx(&mut game), commander, Zone::hand(YOU));
    assert!(!crate::settle::still_holds(&cx(&mut game), &item), "the card left the command zone");
}

/// A commander's static ability of the battlefield alone does nothing from the command zone (CR 113.6).
#[test]
fn a_battlefield_static_ability_does_not_apply_from_the_command_zone() {
    let (mut game, _) = setup(&ANTHEM, YOU);
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    assert_eq!(game.chars(bear).power, Some(2));
}

/// "As long as this is in the command zone, creatures get +1/+1": a static ability that says it functions there does
/// (CR 113.6b), and not on the battlefield.
#[test]
fn a_static_ability_of_the_command_zone_applies_from_there() {
    let (mut game, _) = setup(&COMMAND_ANTHEM, YOU);
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    assert_eq!(game.chars(bear).power, Some(3));
    let (mut game, _) = setup(&BEAR, YOU);
    put(&mut game, &COMMAND_ANTHEM, YOU, Zone::BATTLEFIELD);
    let bear = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    assert_eq!(game.chars(bear).power, Some(2));
}

fn always(_: &dyn Query, _: &Asker) -> bool {
    true
}

/// A state trigger of the battlefield alone (CR 603.8): "When [a state], you gain 2 life".
static STATE_WATCHER: CardDef = CardDef {
    name: "Command Zone State Watcher",
    abilities: &[state_triggered(always, gain_two, "When this is so, you gain 2 life.")],
    ..EMINENT
};

/// A commander's state trigger of the battlefield alone doesn't trigger from the command zone (CR 113.6, 603.8).
#[test]
fn a_battlefield_state_trigger_does_not_trigger_from_the_command_zone() {
    let (mut game, commander) = setup(&STATE_WATCHER, YOU);
    crate::settle::state_triggers_now(&mut cx(&mut game));
    assert!(!game.state.triggers.iter().any(|t| t.source == commander));
    let on_battlefield = put(&mut game, &STATE_WATCHER, YOU, Zone::BATTLEFIELD);
    crate::settle::state_triggers_now(&mut cx(&mut game));
    assert!(game.state.triggers.iter().any(|t| t.source == on_battlefield));
}

/// "You have no maximum hand size": a commander's play rule of the battlefield alone does nothing from the command zone
/// (CR 113.6).
static UNBOUNDED: CardDef = CardDef { name: "Command Zone Unbounded", abilities: &[], play_rules: &[PlayRule::MaximumHandSize(None)], ..EMINENT };

#[test]
fn a_battlefield_play_rule_does_not_apply_from_the_command_zone() {
    let (mut game, _) = setup(&UNBOUNDED, YOU);
    assert_eq!(crate::actions::maximum_hand_size(&cx(&mut game), YOU), Some(7));
    put(&mut game, &UNBOUNDED, YOU, Zone::BATTLEFIELD);
    assert_eq!(crate::actions::maximum_hand_size(&cx(&mut game), YOU), None);
}
