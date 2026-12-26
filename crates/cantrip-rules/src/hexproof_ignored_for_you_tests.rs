//! "Your opponents and permanents your opponents control with hexproof can be the targets of spells and abilities you control as
//! though they didn't have hexproof" (Kaya, Bane of the Dead): `TargetingRuleKind::IgnoreHexproofForYou` (CR 702.11b, 702.11c,
//! 702.11e, 609.4). It lifts hexproof for its controller's spells and abilities alone, of permanents and, with `players`, of
//! players; shroud stays. Over test cards.

use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);

static RELIC: CardDef = CardDef { name: "Hexproof Relic", types: TypeSet::of(&[CardType::Artifact]), keywords: Keywords::of(&[Keyword::Hexproof]), ..CardDef::BLANK };

static SHROUDED: CardDef = CardDef { name: "Shrouded Relic", types: TypeSet::of(&[CardType::Artifact]), keywords: Keywords::of(&[Keyword::Shroud]), ..CardDef::BLANK };

fn opponents_permanent(q: &dyn LayerQuery, source: ObjectId, subject: ObjectId) -> bool {
    q.state().obj(subject).controller != q.state().obj(source).controller
}

static BANE: CardDef = CardDef {
    name: "Hexproof Bane",
    types: TypeSet::of(&[CardType::Enchantment]),
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::IgnoreHexproofForYou { players: true }, applies: opponents_permanent }],
    ..CardDef::BLANK
};

/// The rule about permanents alone.
static SPOTLIGHT: CardDef = CardDef {
    name: "Hexproof Spotlight",
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::IgnoreHexproofForYou { players: false }, applies: opponents_permanent }],
    ..BANE
};

/// "You have hexproof."
static LEYLINE: CardDef = CardDef {
    name: "Hexproof Leyline",
    types: TypeSet::of(&[CardType::Enchantment]),
    player_keywords: &[PlayerKeywordRule { keyword: Keyword::Hexproof, applies: |q, source, player| q.state().obj(source).controller == player }],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&RELIC, &SHROUDED, &BANE, &SPOTLIGHT, &LEYLINE])));
    Game::new(table, &Setup { decks: vec![vec![table.id_of(&RELIC); 20]; 3], ..Default::default() })
}

fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), owner, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// Whether an ability `player` controls, of `source`, can target `target`.
fn targets(g: &Game, source: ObjectId, player: PlayerId, target: Target) -> bool {
    crate::layers::can_target(g.cards, &g.state, &g.log, &Asker::spell(source, player), target)
}

#[test]
fn its_controller_alone_targets_opponents_hexproof_permanents() {
    let mut g = game();
    let bane = put(&mut g, &BANE, YOU);
    let (theirs, shrouded, mine) = (put(&mut g, &RELIC, THEM), put(&mut g, &SHROUDED, THEM), put(&mut g, &RELIC, YOU));
    assert!(targets(&g, bane, YOU, Target::Object(theirs)));
    assert!(!targets(&g, bane, YOU, Target::Object(shrouded)), "shroud is not hexproof (CR 702.18a)");
    assert!(!targets(&g, theirs, THIRD, Target::Object(theirs)), "another opponent's spells are still stopped");
    assert!(!targets(&g, theirs, THEM, Target::Object(mine)), "and opponents' of the rule's controller");
}

#[test]
fn it_ends_with_the_abilities_of_its_source() {
    let mut g = game();
    let bane = put(&mut g, &BANE, YOU);
    let theirs = put(&mut g, &RELIC, THEM);
    cantrip_api::Game::add_effect(&mut cx(&mut g), bane, bane, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert!(!targets(&g, bane, YOU, Target::Object(theirs)));
}

#[test]
fn players_with_hexproof_from_an_effect_or_a_permanent() {
    for permanent in [false, true] {
        let mut g = game();
        let source = put(&mut g, &SPOTLIGHT, YOU);
        let theirs = put(&mut g, &LEYLINE, THEM);
        if !permanent {
            g.state.zone_remove(Zone::BATTLEFIELD, theirs);
            cantrip_api::Game::add_player_effect(&mut cx(&mut g), THEM, theirs, EffectKind::PlayerHexproof, Duration::EndOfTurn);
        }
        assert!(!targets(&g, source, YOU, Target::Player(THEM)), "a rule about permanents says nothing of players");
        let bane = put(&mut g, &BANE, YOU);
        assert!(targets(&g, bane, YOU, Target::Player(THEM)));
        assert!(!targets(&g, bane, THIRD, Target::Player(THEM)), "another opponent is still stopped");
    }
}
