//! Resolved effects about one player's plays (CR 611.2c): "you may play lands and cast spells from that player's hand"
//! (`EffectKind::PlayFromHandOf`, CR 305.1, 601.3) and "that player can't activate abilities" (`EffectKind::PlayerCantActivate`,
//! CR 602.5). Sen Triplets', over test cards.

use crate::actions::priority_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static SOURCE: CardDef = CardDef { name: "Another Hand Test Source", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
static INSTANT: CardDef = CardDef { name: "Another Hand Test Instant", types: TypeSet::of(&[CardType::Instant]), spell: spell(&[], nothing), ..CardDef::BLANK };
static SORCERY: CardDef = CardDef { name: "Another Hand Test Sorcery", types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], nothing), ..CardDef::BLANK };
static LAND: CardDef = CardDef { name: "Another Hand Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
/// An ordinary ability, a mana ability, and a special action, each for nothing.
static ABILITIES: [AbilityDef; 3] = [
    ability(Cost::NONE, nothing, "{0}: Nothing."),
    mana_ability(Cost::NONE, add(Mana::C), "{0}: Add {C}."),
    ability(Cost::NONE, nothing, "A special action.").special_action(),
];
static ENGINE: CardDef = CardDef { name: "Another Hand Test Engine", types: TypeSet::of(&[CardType::Artifact]), abilities: &ABILITIES, ..CardDef::BLANK };

/// Your main phase, you holding priority, with a permanent of yours to be the effects' source.
fn game() -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&SOURCE, &INSTANT, &SORCERY, &LAND, &ENGINE])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    let source = put(&mut game, &SOURCE, YOU, Zone::BATTLEFIELD);
    (game, source)
}

fn put(game: &mut Game, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), owner, zone));
    let timestamp = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = timestamp);
    game.state.zone_push(zone, id);
    id
}

fn effect(game: &mut Game, source: ObjectId, kind: EffectKind) {
    let timestamp = game.state.timestamp();
    game.state.effect_push(ContinuousEffect { source, controller: YOU, timestamp, affected: source, kind, duration: Duration::EndOfTurn, words: Words::NONE });
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// How many ways `player` is offered to do `kind` with `card`, with priority.
fn offered(game: &mut Game, player: PlayerId, kind: ActionKind, card: ObjectId) -> usize {
    priority_options(&mut cx(game), player).iter().filter(|o| o.kind == kind && o.source == Some(card)).count()
}

/// CR 305.1, 601.3, 611.2c: every card in that player's hand, one that arrives later among them, is yours to play too, as the
/// rules let you play one of your own: a land while you have a land play, a sorcery on your turn. The permission is yours alone,
/// about that hand alone, and gives no cast from their graveyard.
#[test]
fn cards_in_the_named_players_hand_are_played_as_your_own_would_be() {
    let (mut game, source) = game();
    let instant = put(&mut game, &INSTANT, THEM, Zone::hand(THEM));
    let land = put(&mut game, &LAND, THEM, Zone::hand(THEM));
    let own = put(&mut game, &INSTANT, YOU, Zone::hand(YOU));
    let buried = put(&mut game, &INSTANT, THEM, Zone::graveyard(THEM));
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, instant), 0, "nothing lets you yet");
    effect(&mut game, source, EffectKind::PlayFromHandOf(THEM));
    let sorcery = put(&mut game, &SORCERY, THEM, Zone::hand(THEM));
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, instant), 1);
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, sorcery), 1, "it arrived after the effect began");
    assert_eq!(offered(&mut game, YOU, ActionKind::PlayLand, land), 1);
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, own), 1, "your own hand as ever");
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, buried), 0);
    assert_eq!(offered(&mut game, THEM, ActionKind::CastSpell, own), 0, "not theirs");
    let turn_player = game.state.player(YOU).lands_played;
    game.state.update_player(YOU, |p| p.lands_played = turn_player + 1);
    assert_eq!(offered(&mut game, YOU, ActionKind::PlayLand, land), 0, "your one land play is used");
    game.state.update_turn(|t| t.active = THEM);
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, sorcery), 0, "a sorcery on their turn");
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, instant), 1);
}

/// CR 602.5, 116.2: the player named can't activate an ability of any object, a mana ability among them, but still takes a
/// special action; the other player is not bound.
#[test]
fn the_named_player_activates_nothing_but_takes_special_actions() {
    let (mut game, source) = game();
    let engine = put(&mut game, &ENGINE, THEM, Zone::BATTLEFIELD);
    let barred = |game: &mut Game, player: PlayerId| {
        let cx = cx(game);
        [0, 1, 2].map(|n| match &ENGINE.abilities[n] {
            AbilityDef::Activated(def) => crate::static_rules::activation_barred(&cx, &[], player, engine, def),
            _ => unreachable!("an activated ability"),
        })
    };
    assert_eq!(barred(&mut game, THEM), [false; 3]);
    effect(&mut game, source, EffectKind::PlayerCantActivate(THEM));
    assert_eq!(barred(&mut game, THEM), [true, true, false]);
    assert_eq!(barred(&mut game, YOU), [false; 3]);
}
