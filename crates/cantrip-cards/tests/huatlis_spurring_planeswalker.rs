//! Huatli's Spurring gives +4/+0 only while its controller controls a Huatli planeswalker. No such card is in the corpus yet,
//! so test-only permanents stand for one.
use std::sync::OnceLock;
use cantrip_api::*;
use cantrip_engine::{CardTable, Game as RulesGame, Setup};
use cantrip_state::{Frame, FrameKind, Span, INLINE_TARGETS};

static HUATLI_WALKER: CardDef = CardDef {
    name: "Spurring Test Huatli",
    types: TypeSet::of(&[CardType::Planeswalker]),
    subtypes: SubtypeSet::of(&[Subtype::Huatli]),
    loyalty: Some(3),
    ..CardDef::BLANK
};
static OTHER_WALKER: CardDef = CardDef { name: "Spurring Test Chandra", subtypes: SubtypeSet::of(&[Subtype::Chandra]), ..HUATLI_WALKER };
/// The planeswalker type without the card type.
static HUATLI_ARTIFACT: CardDef = CardDef { name: "Spurring Test Relic", types: TypeSet::of(&[CardType::Artifact]), loyalty: None, ..HUATLI_WALKER };

const YOU: PlayerId = PlayerId(0);
const OPPONENT: PlayerId = PlayerId(1);

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&HUATLI_WALKER, &OTHER_WALKER, &HUATLI_ARTIFACT])))
}

fn put(game: &mut RulesGame, card: CardId, player: PlayerId) -> ObjectId {
    let id = game.state.push_obj(Obj::new(card, player, Zone::BATTLEFIELD));
    game.state.zone_push(Zone::BATTLEFIELD, id);
    game.state.see_statics();
    id
}

/// The power and toughness of a 1/1 Memnite after `YOU` resolve Huatli's Spurring on it, with `beside` on the battlefield.
fn spurred(beside: Option<(&'static CardDef, PlayerId)>) -> (i32, i32) {
    let mut game = RulesGame::new(table(), &Setup { decks: vec![Vec::new(); 2], ..Default::default() });
    let memnite = put(&mut game, table().find("Memnite").unwrap(), YOU);
    if let Some((card, player)) = beside {
        put(&mut game, table().id_of(card), player);
    }
    let card = table().find("Huatli's Spurring").unwrap();
    let object = game.state.push_obj(Obj::new(card, YOU, Zone::STACK));
    let mut inline_targets = [Target::None; INLINE_TARGETS];
    inline_targets[0] = Target::Object(memnite);
    game.state.stack_push(StackItem {
        chosen: None, event_amount: None, kind: StackKind::Spell, object, ability: AbilityRef { card, index: 0 }, controller: YOU,
        inline_targets, target_count: 1, inline_spec_of: [0; INLINE_TARGETS],
        x: 0, kicked: 0, counted: 0, paid: 0, modes: 0, way: 0, choice: 0,
        subject: Target::None, data: [0; 2], members: Span::default(), serial: 0,
        gift: None, shares: StackItem::NO_SHARES, slot_players: StackItem::NO_SHARES, opponent_choosing: None, target_check: Default::default(), spill: 0, exile_instead: ExileInsteads::NONE,
        flashback: false, attacking: false, since: 0, tapped_since: 0, copied: false, cast_known: u32::MAX,
        acquired: Acquired::OWN, instance: AbilityAcquisition::OWN, words: Words::NONE,
    });
    let serial = game.state.stack.last().unwrap().serial;
    game.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    game.run();
    let chars = game.chars(memnite);
    (chars.power.unwrap(), chars.toughness.unwrap())
}

#[test]
fn a_huatli_planeswalker_you_control_gives_four_power_instead_of_two() {
    assert_eq!(spurred(None), (3, 1));
    assert_eq!(spurred(Some((&HUATLI_WALKER, YOU))), (5, 1));
}

#[test]
fn an_opponents_huatli_or_another_permanent_of_yours_gives_only_two() {
    assert_eq!(spurred(Some((&HUATLI_WALKER, OPPONENT))), (3, 1), "an opponent's Huatli planeswalker");
    assert_eq!(spurred(Some((&OTHER_WALKER, YOU))), (3, 1), "a planeswalker of another type");
    assert_eq!(spurred(Some((&HUATLI_ARTIFACT, YOU))), (3, 1), "a Huatli that is not a planeswalker");
}
