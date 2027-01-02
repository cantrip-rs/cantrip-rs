//! Resolved effects about one player's plays (CR 611.2c): "you may play lands and cast spells from that player's hand"
//! (`EffectKind::PlayFromHandOf`, CR 305.1, 601.3), "you may play the top card of their library" and look at it
//! (`EffectKind::PlayFromLibraryTopOf`, `LookAtLibraryTopOf`), and "that player can't activate abilities"
//! (`EffectKind::PlayerCantActivate`, CR 602.5). Sen Triplets' and Xanathar's, over test cards.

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
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&SOURCE, &INSTANT, &SORCERY, &LAND, &ENGINE, &EVERY_GRAVEYARD, &YOUR_GRAVEYARD])));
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

/// CR 305.1, 601.3: the top card of that player's library and no card below it is yours to play, whichever it is as it comes to the
/// top, as the rules let you play one of your own; nothing is with their library empty. The permission is yours alone and says
/// nothing of your own library. Two effects of one source are one permission, and one of another source is another.
#[test]
fn the_top_card_of_the_named_players_library_is_played_as_your_own_would_be() {
    let (mut game, source) = game();
    let library = Zone::library(THEM);
    let [instant, land, sorcery] = [&INSTANT, &LAND, &SORCERY].map(|def| put(&mut game, def, THEM, library));
    let own = put(&mut game, &INSTANT, YOU, Zone::library(YOU));
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, instant), 0, "nothing lets you yet");
    let top = |any_color| EffectKind::PlayFromLibraryTopOf { owner: THEM, any_color };
    effect(&mut game, source, top(true));
    effect(&mut game, source, top(true));
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, instant), 1);
    assert_eq!(offered(&mut game, YOU, ActionKind::PlayLand, land), 0, "not on top");
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, own), 0, "nor your own library");
    let other = put(&mut game, &SOURCE, YOU, Zone::BATTLEFIELD);
    effect(&mut game, other, top(false));
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, instant), 2, "another source's is another permission");
    game.state.update_turn(|t| t.priority = THEM);
    assert_eq!(offered(&mut game, THEM, ActionKind::CastSpell, instant), 0, "not theirs");
    game.state.update_turn(|t| t.priority = YOU);
    game.state.zone_remove(library, instant);
    assert_eq!(offered(&mut game, YOU, ActionKind::PlayLand, land), 2);
    let played = game.state.player(YOU).lands_played;
    game.state.update_player(YOU, |p| p.lands_played = played + 1);
    assert_eq!(offered(&mut game, YOU, ActionKind::PlayLand, land), 0, "your one land play is used");
    game.state.zone_remove(library, land);
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, sorcery), 2);
    game.state.update_turn(|t| t.active = THEM);
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, sorcery), 0, "a sorcery on their turn");
    game.state.zone_remove(library, sorcery);
    assert!(priority_options(&mut cx(&mut game), YOU).iter().all(|o| o.kind != ActionKind::CastSpell));
}

/// CR 101.2: a rule that you can't cast spells from another player's library, or from anywhere, holds against the permission; a
/// land is played all the same.
#[test]
fn a_player_who_cannot_cast_spells_casts_none_from_the_top_of_another_players_library() {
    let (mut game, source) = game();
    let instant = put(&mut game, &INSTANT, THEM, Zone::library(THEM));
    let land = put(&mut game, &LAND, THEM, Zone::library(THEM));
    effect(&mut game, source, EffectKind::PlayFromLibraryTopOf { owner: THEM, any_color: true });
    effect(&mut game, source, EffectKind::CantCastSpellsFrom(YOU, CastZones::all_but_their(&[ZoneKind::Hand])));
    assert_eq!(offered(&mut game, YOU, ActionKind::CastSpell, instant), 0);
    game.state.zone_remove(Zone::library(THEM), instant);
    assert_eq!(offered(&mut game, YOU, ActionKind::PlayLand, land), 1);
}

/// CR 401.2: the look is the named library's top card, for the effect's controller; it is no look at your own library, and to play
/// a card is not to look at it.
#[test]
fn only_the_effects_controller_looks_at_the_top_of_the_named_library() {
    let (mut game, source) = game();
    effect(&mut game, source, EffectKind::PlayFromLibraryTopOf { owner: THEM, any_color: true });
    assert!(!game.may_look_at_library_top(YOU, THEM));
    effect(&mut game, source, EffectKind::LookAtLibraryTopOf(THEM));
    let looks = [(YOU, THEM), (THEM, THEM), (YOU, YOU), (THEM, YOU)].map(|(player, owner)| game.may_look_at_library_top(player, owner));
    assert_eq!(looks, [true, false, false, false]);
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

fn a_land_card(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    (player == asker.controller && q.chars(card).is(CardType::Land)).then_some(Cost::NONE)
}

/// "You may play lands from graveyards", and the same of your graveyard alone.
static EVERY_GRAVEYARD: CardDef = CardDef {
    name: "Another Hand Test Every Graveyard",
    types: TypeSet::of(&[CardType::Artifact]),
    granted_ways: &[GrantedWay { text: "Play a land from any graveyard.", cost: a_land_card, lands: true, permission: true, any_graveyard: true, ..GrantedWay::CAST }],
    ..CardDef::BLANK
};
static YOUR_GRAVEYARD: CardDef = CardDef {
    name: "Another Hand Test Your Graveyard",
    types: TypeSet::of(&[CardType::Artifact]),
    granted_ways: &[GrantedWay { text: "Play a land from your graveyard.", cost: a_land_card, lands: true, permission: true, ..GrantedWay::CAST }],
    ..CardDef::BLANK
};

/// CR 305.1, 601.3: a permission to play lands that names every graveyard is offered for a land card in another player's graveyard and
/// in your own; one that says "your graveyard" for your own alone, also while the other is there. Neither is the other player's.
#[test]
fn a_land_in_another_players_graveyard_is_played_by_a_way_that_names_every_graveyard() {
    let (mut game, _) = game();
    let theirs = put(&mut game, &LAND, THEM, Zone::graveyard(THEM));
    let yours = put(&mut game, &LAND, YOU, Zone::graveyard(YOU));
    put(&mut game, &YOUR_GRAVEYARD, YOU, Zone::BATTLEFIELD);
    assert_eq!([theirs, yours].map(|land| offered(&mut game, YOU, ActionKind::PlayLand, land)), [0, 1]);
    put(&mut game, &EVERY_GRAVEYARD, YOU, Zone::BATTLEFIELD);
    assert_eq!([theirs, yours].map(|land| offered(&mut game, YOU, ActionKind::PlayLand, land)), [1, 2]);
    game.state.update_turn(|t| t.active = THEM);
    assert_eq!([theirs, yours].map(|land| offered(&mut game, THEM, ActionKind::PlayLand, land)), [0, 0]);
}
