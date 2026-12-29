//! The targeting rules a resolved spell or ability makes for a duration (CR 611.2a, 611.2c), over test cards:
//! `LastingRuleKind::HexproofIgnoredForYou` ("... can be the targets of spells and abilities you control as though they didn't
//! have hexproof", CR 702.11e: Detection Tower) and `CantBeTargetedByOpponents` ("can't be the target of spells or abilities your
//! opponents control": Vines of Vastwood) and `CantBeTargetedBySpellsOf` ("can't be the targets of blue or black spells": Autumn's
//! Veil). "You" is the player who controlled what made the rule.

use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::ContinuousEffect;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);

static RELIC: CardDef = CardDef { name: "Lasting Relic", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
static HEXPROOF: CardDef = CardDef { name: "Lasting Hexproof Bear", types: TypeSet::of(&[CardType::Creature]), keywords: Keywords::of(&[Keyword::Hexproof]), ..CardDef::BLANK };
static HEXPROOF_RELIC: CardDef = CardDef { name: "Lasting Hexproof Relic", types: TypeSet::of(&[CardType::Artifact]), ..HEXPROOF };
static FROM_RED: CardDef = CardDef { name: "Lasting Red-Proof Bear", types: TypeSet::of(&[CardType::Creature]), hexproof_from: HexproofFrom::color(Color::Red), ..CardDef::BLANK };
static SHROUDED: CardDef = CardDef { name: "Lasting Shrouded Bear", types: TypeSet::of(&[CardType::Creature]), keywords: Keywords::of(&[Keyword::Shroud]), ..CardDef::BLANK };
static SHROUDLESS: CardDef = CardDef { name: "Lasting Plain Bear", types: TypeSet::of(&[CardType::Creature]), ..CardDef::BLANK };
static RED: CardDef = CardDef { name: "Lasting Red Source", types: TypeSet::of(&[CardType::Artifact]), colors: Some(ColorSet::of(Color::Red)),..CardDef::BLANK };

fn their_creatures(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) != asker.controller
}

fn your_creatures(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) == asker.controller
}

fn named(_: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    about == Target::Object(id)
}

static RULES: CardDef = CardDef {
    name: "Lasting Targeting Rules",
    types: TypeSet::of(&[CardType::Artifact]),
    lasting_rules: &[
        LastingRule { text: "Players and creatures.", rule: LastingRuleKind::HexproofIgnoredForYou { players: true }, applies: their_creatures },
        LastingRule { text: "Creatures.", rule: LastingRuleKind::HexproofIgnoredForYou { players: false }, applies: their_creatures },
        LastingRule { text: "That creature.", rule: LastingRuleKind::CantBeTargetedByOpponents, applies: named },
        LastingRule { text: "Your creatures.", rule: LastingRuleKind::CantBeTargetedBySpellsOf(ColorSet::of(Color::Red).with(Color::Black)), applies: your_creatures },
    ],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&RELIC, &HEXPROOF, &HEXPROOF_RELIC, &FROM_RED, &SHROUDED, &SHROUDLESS, &RED, &RULES])));
    Game::new(table, &Setup { decks: vec![vec![table.id_of(&RELIC); 20]; 3], ..Default::default() })
}

fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), owner, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// The rule of number `index`, made by a spell or ability of `source` that `you` controlled.
fn rule(g: &mut Game, source: ObjectId, you: PlayerId, index: u8, about: Target, duration: Duration) {
    let (timestamp, card) = (g.state.timestamp(), g.cards.id_of(&RULES));
    let kind = EffectKind::LastingRule { card, index, about, value: 0 };
    g.state.effect_push(ContinuousEffect { source, controller: you, timestamp, affected: source, kind, duration, words: Words::NONE });
}

/// Whether a spell of `player`'s, `source`, can target `target`.
fn targets(g: &Game, source: ObjectId, player: PlayerId, target: Target) -> bool {
    crate::layers::can_target(g.cards, &g.state, &g.log, &Asker::spell(source, player), target)
}

#[test]
fn hexproof_is_ignored_for_the_rules_controller_of_creatures_there_and_later() {
    let mut g = game();
    let (source, red) = (put(&mut g, &RULES, YOU), put(&mut g, &RED, YOU));
    let (bear, from_red, shrouded, relic) = (put(&mut g, &HEXPROOF, THEM), put(&mut g, &FROM_RED, THEM), put(&mut g, &SHROUDED, THEM), put(&mut g, &HEXPROOF_RELIC, THEM));
    assert!(!targets(&g, red, YOU, Target::Object(bear)) && !targets(&g, red, YOU, Target::Object(from_red)));
    rule(&mut g, source, YOU, 1, Target::None, Duration::EndOfTurn);
    // The rule is its controller's though its source has gone, or is another's now (CR 611.2a).
    cantrip_api::Game::exile_all(&mut cx(&mut g), &[source]);
    let late = put(&mut g, &HEXPROOF, THIRD);
    for id in [bear, from_red, late] {
        assert!(targets(&g, red, YOU, Target::Object(id)));
        assert!(!targets(&g, red, if id == late { THEM } else { THIRD }, Target::Object(id)), "another player's spells are still stopped");
    }
    assert!(!targets(&g, red, YOU, Target::Object(shrouded)), "shroud is not hexproof (CR 702.18a)");
    assert!(!targets(&g, red, YOU, Target::Object(relic)), "outside the set");
}

#[test]
fn players_hexproof_is_ignored_only_where_the_rule_names_players() {
    for (index, reached) in [(0, true), (1, false)] {
        let mut g = game();
        let source = put(&mut g, &RULES, YOU);
        for player in [YOU, THEM] {
            cantrip_api::Game::add_player_effect(&mut cx(&mut g), player, source, EffectKind::PlayerHexproof, Duration::EndOfTurn);
        }
        assert!(!targets(&g, source, YOU, Target::Player(THEM)));
        rule(&mut g, source, YOU, index, Target::None, Duration::EndOfTurn);
        assert_eq!(targets(&g, source, YOU, Target::Player(THEM)), reached);
        assert!(!targets(&g, source, THIRD, Target::Player(THEM)), "another opponent is still stopped");
        assert!(!targets(&g, source, THEM, Target::Player(YOU)), "and opponents of the rule's controller");
    }
}

#[test]
fn a_named_permanent_cant_be_targeted_by_opponents_of_who_made_the_rule() {
    let mut g = game();
    let source = put(&mut g, &RULES, YOU);
    let (bear, other) = (put(&mut g, &HEXPROOF, THEM), put(&mut g, &HEXPROOF, THEM));
    rule(&mut g, source, YOU, 2, Target::Object(bear), Duration::EndOfTurn);
    // Nothing that ignores hexproof helps (CR 702.11e), nor does losing all abilities (CR 613.1f).
    rule(&mut g, source, THIRD, 1, Target::None, Duration::EndOfTurn);
    cantrip_api::Game::add_effect(&mut cx(&mut g), source, bear, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    let controller_of = |g: &mut Game, player| cantrip_api::Game::add_effect(&mut cx(g), source, bear, EffectKind::Control(player), Duration::Indefinite);
    for controller in [THEM, YOU, THIRD] {
        controller_of(&mut g, controller);
        assert!(targets(&g, source, YOU, Target::Object(bear)));
        assert!(!targets(&g, source, THEM, Target::Object(bear)), "its own controller included");
        assert!(!targets(&g, source, THIRD, Target::Object(bear)));
    }
    assert!(targets(&g, source, THEM, Target::Object(other)), "another creature is not named");
    // A spell not yet cast is judged by who would cast it (CR 601.2c): it reads nothing else of the spell.
    let card = g.state.push_obj(Obj::new(g.cards.id_of(&RELIC), THEM, Zone::hand(THEM)));
    g.state.zone_push(Zone::hand(THEM), card);
    assert!(!targets(&g, card, THEM, Target::Object(bear)));
    assert!(targets(&g, card, THEM, Target::Object(other)));
}

/// "Can't be the targets of red or black spells" (CR 601.2c, 608.2b): a spell of one of those colors, any player's, and no ability of a
/// source of them; of the creatures the set takes in now, and the colors as the text that made the rule has them (CR 612.1).
#[test]
fn spells_of_the_colors_a_rule_names_cant_target_what_it_takes_in() {
    let mut g = game();
    let (source, red) = (put(&mut g, &RULES, YOU), put(&mut g, &RED, THEM));
    let (yours, theirs, relic) = (put(&mut g, &SHROUDLESS, YOU), put(&mut g, &SHROUDLESS, THEM), put(&mut g, &RELIC, YOU));
    let ability = Asker::ability(red, THEM, AbilityInstance::new(g.cards.rule(g.cards.id_of(&RULES), RuleList::LastingRules, 0), Acquired::OWN), None);
    rule(&mut g, source, YOU, 3, Target::None, Duration::EndOfTurn);
    let late = put(&mut g, &SHROUDLESS, YOU);
    for id in [yours, late] {
        assert!(!targets(&g, red, THEM, Target::Object(id)) && !targets(&g, red, YOU, Target::Object(id)), "whoever controls the spell");
        assert!(targets(&g, source, THEM, Target::Object(id)), "a colorless spell");
        assert!(crate::layers::can_target(g.cards, &g.state, &g.log, &ability, Target::Object(id)), "an ability of a red source");
    }
    assert!(targets(&g, red, THEM, Target::Object(theirs)) && targets(&g, red, THEM, Target::Object(relic)), "outside the set");
    // Which targets a spell not yet cast is judged for as the spell it would be.
    let readers = crate::layers::targeting_readers(g.cards, &g.state, &g.log).expect("some read the spell");
    assert!(readers.read_by(Target::Object(yours)) && !readers.read_by(Target::Object(theirs)) && !readers.read_by(Target::Object(relic)));

    let at = g.state.effects.len() - 1;
    let changed = ContinuousEffect { words: Words::NONE.changed(Word::Color(Color::Red), Word::Color(Color::Green)), ..g.state.effects[at] };
    g.state.effect_set(at, changed);
    assert!(targets(&g, red, THEM, Target::Object(yours)), "\"green or black spells\"");
}

#[test]
fn a_rule_about_a_turn_to_come_says_nothing_yet() {
    let mut g = game();
    let source = put(&mut g, &RULES, YOU);
    let (bear, hexproof) = (put(&mut g, &RED, THEM), put(&mut g, &HEXPROOF, THEM));
    rule(&mut g, source, YOU, 1, Target::None, Duration::DuringNextTurnOf(YOU));
    rule(&mut g, source, YOU, 2, Target::Object(bear), Duration::DuringNextTurnOf(YOU));
    assert!(!targets(&g, source, YOU, Target::Object(hexproof)));
    assert!(targets(&g, source, THEM, Target::Object(bear)));
}
