//! Forced landwalk positions: CR 702.14, 612.2, 613.1d/f. No random game play.
use super::*;
use crate::Setup;
use cantrip_api::Game as Rules;
const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
// Expected rules data, independent of the core's mapping table.
const SNOW_CASES: [(Keyword, Subtype); 5] = [
    (Keyword::SnowPlainswalk, Subtype::Plains), (Keyword::SnowIslandwalk, Subtype::Island),
    (Keyword::SnowSwampwalk, Subtype::Swamp), (Keyword::SnowMountainwalk, Subtype::Mountain),
    (Keyword::SnowForestwalk, Subtype::Forest),
];
static CREATURE: CardDef = CardDef {
    name: "Walker", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK
};
fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}
fn position(keyword: Keyword, land_type: Option<Subtype>, supertype: Supertypes, land_owner: PlayerId) -> (Game, ObjectId, ObjectId, ObjectId) {
    let land = Box::leak(Box::new(CardDef { name: "Walked land", types: TypeSet::of(&[CardType::Land]),
        subtypes: land_type.map_or(SubtypeSet::NONE, |t| SubtypeSet::NONE.with(t)), supertypes: supertype, ..CardDef::BLANK }));
    let walker = Box::leak(Box::new(CardDef { name: "Attacking walker", keywords: Keywords::of(&[keyword]), ..CREATURE }));
    let cards = Box::leak(Box::new(CardTable::new([walker, &CREATURE, land, &SNOW, &BASIC, &LEGENDARY, &ARTIFACT_LANDS, &IGNORE_FOREST, &IGNORE_ALL, &LIMITED, &REFUSE, &REACHES_ELVES, &ONLY_REACH])));
    let deck = vec![cards.id_of(&CREATURE); 20];
    let mut g = Game::new(cards, &Setup { decks: vec![deck; 2], ..Default::default() });
    while !g.state.agenda.is_empty() { g.state.frame_remove(0); }
    g.state.frame_push(Frame::new(FrameKind::Settle));
    g.state.update_turn(|t| { t.active = YOU; t.number = 1; t.set_step(Step::DeclareBlockers); });
    let mut put = |card, owner| {
        let id = g.state.push_obj(Obj::new(card, owner, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, id); id
    };
    let attacker = put(cards.id_of(walker), YOU);
    let blocker = put(cards.id_of(&CREATURE), THEM);
    let land = put(cards.id_of(land), land_owner);
    (g, attacker, blocker, land)
}
fn supertype(basic: bool, legendary: bool, snow: bool) -> Supertypes { Supertypes { basic, legendary, snow, world: false } }
fn blockable(g: &mut Game, attacker: ObjectId, blocker: ObjectId) -> bool { can_block(&cx(g), blocker, attacker, &[]) }

#[test]
fn snow_basic_landwalk_requires_both_current_snow_and_the_correct_land_type() {
    for (walk, land_type) in SNOW_CASES {
        for (actual, snow, blocks) in [(land_type, true, false), (land_type, false, true), (Subtype::Desert, true, true)] {
            let (mut g, a, b, _) = position(walk, Some(actual), supertype(true, false, snow), THEM);
            assert_eq!(blockable(&mut g, a, b), blocks, "{walk:?}, {actual:?}, snow {snow}");
            assert!(!cx(&mut g).chars(a).has(Keyword::landwalk(land_type).unwrap()), "raw keyword membership stays exact");
        }
        let (mut g, a, b, _) = position(walk, Some(land_type), supertype(true, false, true), YOU);
        assert!(blockable(&mut g, a, b), "only the defender's lands count");
    }
}

/// CR 702.14c: snow landwalk of a land type that is no basic land type - Barbarian Guides' "snow landwalk of the chosen
/// type" - needs a snow land of that type, and neither a non-snow one nor a snow land of another type.
#[test]
fn snow_landwalk_of_a_nonbasic_land_type_requires_a_snow_land_of_that_type() {
    for (walk, land_type) in [(Keyword::SnowGatewalk, Subtype::Gate), (Keyword::SnowDesertwalk, Subtype::Desert),
        (Keyword::SnowUrzaswalk, Subtype::Urzas), (Keyword::SnowCavewalk, Subtype::Cave)] {
        for (actual, snow, blocks) in [(land_type, true, false), (land_type, false, true), (Subtype::Lair, true, true)] {
            let (mut g, a, b, _) = position(walk, Some(actual), supertype(false, false, snow), THEM);
            assert_eq!(blockable(&mut g, a, b), blocks, "{walk:?}, {actual:?}, snow {snow}");
        }
        let (mut g, a, b, _) = position(walk, Some(land_type), supertype(false, false, true), YOU);
        assert!(blockable(&mut g, a, b), "only the defender's lands count");
    }
}

/// CR 702.14c: landwalk of a land type that is no basic land type - Illusionary Presence's "landwalk of the chosen type" -
/// needs a land of that type, snow or not, and not a land of another type.
#[test]
fn landwalk_of_a_nonbasic_land_type_requires_a_land_of_that_type() {
    for (walk, land_type) in [(Keyword::Gatewalk, Subtype::Gate), (Keyword::Urzaswalk, Subtype::Urzas),
        (Keyword::Cavewalk, Subtype::Cave), (Keyword::PowerPlantwalk, Subtype::PowerPlant)] {
        for (actual, snow, blocks) in [(land_type, false, false), (land_type, true, false), (Subtype::Lair, false, true)] {
            let (mut g, a, b, _) = position(walk, Some(actual), supertype(false, false, snow), THEM);
            assert_eq!(blockable(&mut g, a, b), blocks, "{walk:?}, {actual:?}, snow {snow}");
        }
        let (mut g, a, b, _) = position(walk, Some(land_type), supertype(false, false, false), YOU);
        assert!(blockable(&mut g, a, b), "only the defender's lands count");
    }
}

#[test]
fn all_landwalk_qualifiers_require_a_land_and_the_current_qualifier() {
    for (walk, subtype, yes, no) in [
        (Keyword::Desertwalk, Some(Subtype::Desert), supertype(false, false, false), None),
        (Keyword::SnowLandwalk, None, supertype(false, false, true), Some(supertype(false, false, false))),
        (Keyword::NonbasicLandwalk, Some(Subtype::Forest), supertype(false, false, false), Some(supertype(true, false, false))),
        (Keyword::LegendaryLandwalk, None, supertype(false, true, false), Some(supertype(false, false, false))),
    ] {
        let (mut g, a, b, land) = position(walk, subtype, yes, THEM);
        assert!(!blockable(&mut g, a, b), "{walk:?} qualifies");
        cx(&mut g).add_effect(land, land, EffectKind::SetTypes(TypeSet::of(&[CardType::Artifact])), Duration::EndOfTurn);
        assert!(blockable(&mut g, a, b), "{walk:?} requires the land card type");
        let (mut g, a, b, _) = position(walk, if no.is_none() { Some(Subtype::Island) } else { subtype }, no.unwrap_or(yes), THEM);
        assert!(blockable(&mut g, a, b), "{walk:?} wrong qualifier");
    }
}

#[test]
fn ordinary_landwalk_works_through_snow_and_non_snow_lands() {
    for (walk, land_type) in Keyword::LANDWALKS {
        for snow in [false, true] {
            let (mut g, a, b, _) = position(walk, Some(land_type), supertype(true, false, snow), THEM);
            assert!(!blockable(&mut g, a, b));
        }
    }
}

#[test]
fn text_changes_preserve_snow_and_change_blocking_eligibility() {
    let (mut g, a, b, _) = position(Keyword::SnowForestwalk, Some(Subtype::Island), supertype(true, false, false), THEM);
    cx(&mut g).add_effect(a, a, EffectKind::ChangeText { from: Word::Subtype(Subtype::Forest), to: Word::Subtype(Subtype::Island) }, Duration::EndOfTurn);
    assert_eq!(cx(&mut g).chars(a).keywords, Keywords::of(&[Keyword::SnowIslandwalk]));
    assert!(blockable(&mut g, a, b), "an ordinary Island still does not qualify");
    let (mut g, a, b, _) = position(Keyword::SnowForestwalk, Some(Subtype::Island), supertype(true, false, true), THEM);
    assert!(blockable(&mut g, a, b));
    cx(&mut g).add_effect(a, a, EffectKind::ChangeText { from: Word::Subtype(Subtype::Forest), to: Word::Subtype(Subtype::Island) }, Duration::EndOfTurn);
    assert!(!blockable(&mut g, a, b));
}

#[test]
fn named_removal_includes_snow_but_granting_is_exact_and_later_grants_survive() {
    let (mut g, a, b, _) = position(Keyword::SnowForestwalk, Some(Subtype::Forest), supertype(true, false, true), THEM);
    cx(&mut g).add_effect(a, a, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Forestwalk])), Duration::EndOfTurn);
    assert!(!cx(&mut g).chars(a).keywords.has_landwalk());
    assert!(blockable(&mut g, a, b));
    cx(&mut g).add_effect(a, a, EffectKind::AddKeywords(Keywords::of(&[Keyword::Forestwalk])), Duration::EndOfTurn);
    assert_eq!(cx(&mut g).chars(a).keywords, Keywords::of(&[Keyword::Forestwalk]));
    assert!(!blockable(&mut g, a, b));
    cx(&mut g).add_effect(a, a, EffectKind::LoseKeywords(Keywords::LANDWALKS), Duration::EndOfTurn);
    assert!(!cx(&mut g).chars(a).keywords.has_landwalk());
}

#[test]
fn a_lands_type_and_controller_changes_update_snow_walk_eligibility() {
    let (mut g, a, b, land) = position(Keyword::SnowForestwalk, Some(Subtype::Island), supertype(true, false, true), THEM);
    assert!(blockable(&mut g, a, b));
    cx(&mut g).add_effect(land, land, EffectKind::AddSubtype(Subtype::Forest), Duration::EndOfTurn);
    assert!(!blockable(&mut g, a, b));
    cx(&mut g).add_effect(land, land, EffectKind::Control(YOU), Duration::EndOfTurn);
    assert!(blockable(&mut g, a, b));
}

fn lands(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool { c.is(CardType::Land) }
fn snow(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) { c.supertypes.snow = true; }
fn basic(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) { c.supertypes.basic = true; }
fn legendary(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) { c.supertypes.legendary = true; }
static SNOW: CardDef = CardDef { name: "Snow setter", types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Type, lands, snow, "Lands are snow.")], ..CardDef::BLANK };
static BASIC: CardDef = CardDef { name: "Basic setter", types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Type, lands, basic, "Lands are basic.")], ..CardDef::BLANK };
static LEGENDARY: CardDef = CardDef { name: "Legendary setter", types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Type, lands, legendary, "Lands are legendary.")], ..CardDef::BLANK };

#[test]
fn supertype_changes_are_read_from_the_current_layers_in_both_directions() {
    for (walk, setter, before) in [(Keyword::SnowForestwalk, &SNOW, true), (Keyword::SnowLandwalk, &SNOW, true),
        (Keyword::LegendaryLandwalk, &LEGENDARY, true), (Keyword::NonbasicLandwalk, &BASIC, false)] {
        let (mut g, a, b, _) = position(walk, Some(Subtype::Forest), supertype(false, false, false), THEM);
        assert_eq!(blockable(&mut g, a, b), before);
        let id = g.state.push_obj(Obj::new(g.cards.id_of(setter), YOU, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, id);
        g.state.see_statics();
        assert_eq!(blockable(&mut g, a, b), !before, "{walk:?} gains its new qualifier");
        cx(&mut g).return_to_hand(&[id]);
        assert_eq!(blockable(&mut g, a, b), before, "{walk:?} loses the qualifier again");
    }
}

#[test]
fn each_snow_land_type_changes_without_losing_the_snow_restriction() {
    for (walk, from) in SNOW_CASES {
        for (new, to) in SNOW_CASES {
            let (mut g, a, _, _) = position(walk, None, supertype(false, false, false), THEM);
            cx(&mut g).add_effect(a, a, EffectKind::ChangeText { from: Word::Subtype(from), to: Word::Subtype(to) }, Duration::EndOfTurn);
            assert_eq!(cx(&mut g).chars(a).keywords, Keywords::of(&[new]));
        }
    }
}

fn artifacts_too(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) { c.types = c.types.with(CardType::Artifact); }
static ARTIFACT_LANDS: CardDef = CardDef { name: "Artifact setter", types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Type, lands, artifacts_too, "Lands are artifacts in addition to their other types.")], ..CardDef::BLANK };

/// CR 702.14c: artifact landwalk (Vectis Gloves) needs a land that is an artifact now, under the defending player's control: no
/// other land, no artifact that is no land, and none of the attacking player's.
#[test]
fn artifact_landwalk_requires_the_defenders_current_artifact_land() {
    let (mut g, a, b, land) = position(Keyword::ArtifactLandwalk, None, supertype(false, false, false), THEM);
    assert!(blockable(&mut g, a, b), "a land that is no artifact");
    cx(&mut g).add_effect(land, land, EffectKind::SetTypes(TypeSet::of(&[CardType::Artifact, CardType::Land])), Duration::EndOfTurn);
    assert!(!blockable(&mut g, a, b), "an artifact land");
    cx(&mut g).add_effect(land, land, EffectKind::Control(YOU), Duration::EndOfTurn);
    assert!(blockable(&mut g, a, b), "only the defender's lands count");
    let (mut g, a, b, land) = position(Keyword::ArtifactLandwalk, None, supertype(false, false, false), THEM);
    cx(&mut g).add_effect(land, land, EffectKind::SetTypes(TypeSet::of(&[CardType::Artifact])), Duration::EndOfTurn);
    assert!(blockable(&mut g, a, b), "an artifact that is no land");
    // A static ability that makes lands artifacts is read through the layers, for as long as it is there.
    let (mut g, a, b, _) = position(Keyword::ArtifactLandwalk, None, supertype(true, false, false), THEM);
    let id = g.state.push_obj(Obj::new(g.cards.id_of(&ARTIFACT_LANDS), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    assert!(!blockable(&mut g, a, b), "made an artifact by another permanent");
    cx(&mut g).return_to_hand(&[id]);
    assert!(blockable(&mut g, a, b), "an artifact no longer");
    // "Loses landwalk" takes this one with the others.
    let (mut g, a, _, _) = position(Keyword::ArtifactLandwalk, None, supertype(false, false, false), THEM);
    cx(&mut g).add_effect(a, a, EffectKind::LoseKeywords(Keywords::LANDWALKS), Duration::EndOfTurn);
    assert!(!cx(&mut g).chars(a).keywords.has_landwalk());
}

/// CR 612.4, 612.2: a token's landwalk names the land type of the text that made it - Chasm Skulker's Squids, made by its
/// ability under a Magical Hack that changed Island to Swamp, have swampwalk - and a snow landwalk keeps its snow. Printed
/// text, or a change of a word the token's landwalk does not name, leaves it as it is.
#[test]
fn a_tokens_landwalk_names_the_land_type_of_the_text_that_made_it() {
    let swamp = Words::NONE.changed(Word::Subtype(Subtype::Island), Word::Subtype(Subtype::Swamp));
    for (walk, words, now, blocks) in [
        (Keyword::Islandwalk, swamp, Keyword::Swampwalk, false),
        (Keyword::SnowIslandwalk, swamp, Keyword::SnowSwampwalk, false),
        (Keyword::Islandwalk, Words::NONE, Keyword::Islandwalk, true),
        (Keyword::Forestwalk, swamp, Keyword::Forestwalk, true),
    ] {
        let (mut g, attacker, blocker, _) = position(walk, Some(Subtype::Swamp), supertype(true, false, true), THEM);
        let card = g.state.obj(attacker).card;
        let token = Rules::create_tokens_worded(&mut cx(&mut g), &[(card, YOU)], false, None, words).expect("nothing is asked")[0];
        assert_eq!(cx(&mut g).chars(token).keywords, Keywords::of(&[now]), "{walk:?} under {words:?}");
        assert_eq!(blockable(&mut g, token, blocker), blocks, "{walk:?} under {words:?}");
    }
}

#[test]
fn high_keyword_bits_survive_rollback_and_change_loop_identity() {
    let (mut g, a, _, _) = position(Keyword::SnowForestwalk, None, supertype(false, false, false), THEM);
    let before = crate::loops::position(&g.state);
    let mark = g.state.mark();
    cx(&mut g).add_effect(a, a, EffectKind::AddKeywords(Keywords::of(&[Keyword::Desertwalk])), Duration::EndOfTurn);
    let desert = crate::loops::position(&g.state);
    assert_ne!(desert, before);
    assert!(cx(&mut g).chars(a).has(Keyword::Desertwalk));
    g.state.rollback(mark);
    // Same effect structure and timestamp, differing only in bits above 63: both high words must be hashed.
    cx(&mut g).add_effect(a, a, EffectKind::AddKeywords(Keywords::of(&[Keyword::SnowLandwalk])), Duration::EndOfTurn);
    assert_ne!(crate::loops::position(&g.state), desert);
    g.state.rollback(mark);
    assert_eq!(crate::loops::position(&g.state), before);
    assert_eq!(cx(&mut g).chars(a).keywords, Keywords::of(&[Keyword::SnowForestwalk]));
}


fn ignore_forest(q: &dyn Query, asker: &Asker, _: ObjectId, _: ObjectId) -> Keywords {
    Keyword::landwalk(q.words(asker.source).subtype(Subtype::Forest)).map_or(Keywords::NONE, |walk| Keywords::of(&[walk]))
}
fn ignore_all(_: &dyn Query, _: &Asker, _: ObjectId, _: ObjectId) -> Keywords { Keywords::LANDWALKS }
fn ignore_for_yours(q: &dyn Query, asker: &Asker, blocker: ObjectId, _: ObjectId) -> Keywords {
    if q.controller(blocker) == asker.controller { Keywords::LANDWALKS } else { Keywords::NONE }
}
fn refuse(_: &dyn Query, _: ObjectId, _: ObjectId, _: ObjectId) -> bool { false }
static IGNORE_FOREST: CardDef = CardDef { name: "Forestwalk blocking exception", types: TypeSet::of(&[CardType::Enchantment]),
    landwalk_exceptions: &[ignore_forest], ..CardDef::BLANK };
static IGNORE_ALL: CardDef = CardDef { name: "All landwalk blocking exception", landwalk_exceptions: &[ignore_all], ..IGNORE_FOREST };
static LIMITED: CardDef = CardDef { name: "Scoped landwalk blocking exception", landwalk_exceptions: &[ignore_for_yours], ..IGNORE_FOREST };
static REFUSE: CardDef = CardDef { name: "Forbid blocking", block_rules: &[refuse], ..IGNORE_FOREST };
fn put_rule(g: &mut Game, def: &'static CardDef, owner: PlayerId) -> ObjectId {
    let id=g.state.push_obj(Obj::new(g.cards.id_of(def),owner,Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD,id); g.state.see_statics(); id
}
fn excepted_blockable(g: &mut Game, attacker: ObjectId, blocker: ObjectId) -> bool {
    let cx=cx(g); let sources=blocking_rule_sources(&cx); can_block(&cx,blocker,attacker,&sources)
}

#[test]
fn named_landwalk_exceptions_include_snow_without_removing_abilities() {
    for walk in [Keyword::Forestwalk, Keyword::SnowForestwalk] {
        let (mut g,a,b,_)=position(walk,Some(Subtype::Forest),supertype(true,false,true),THEM);
        assert!(!excepted_blockable(&mut g,a,b));
        put_rule(&mut g,&IGNORE_FOREST,THEM);
        assert!(excepted_blockable(&mut g,a,b));
        assert!(cx(&mut g).chars(a).has(walk));
        assert!(g.cards.block_rules[g.cards.id_of(&IGNORE_FOREST).0 as usize]);
    }
}
#[test]
fn ignoring_one_landwalk_preserves_others_and_every_other_blocking_restriction() {
    let (mut g,a,b,land)=position(Keyword::Forestwalk,Some(Subtype::Forest),supertype(true,false,true),THEM);
    put_rule(&mut g,&IGNORE_FOREST,THEM);
    cx(&mut g).add_effect(a,a,EffectKind::AddKeywords(Keywords::of(&[Keyword::Islandwalk])),Duration::EndOfTurn);
    cx(&mut g).add_effect(land,land,EffectKind::AddSubtype(Subtype::Island),Duration::EndOfTurn);
    assert!(!excepted_blockable(&mut g,a,b));
    put_rule(&mut g,&IGNORE_ALL,THEM);
    assert!(excepted_blockable(&mut g,a,b));
    cx(&mut g).add_effect(a,a,EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying])),Duration::EndOfTurn);
    assert!(!excepted_blockable(&mut g,a,b));
    cx(&mut g).add_effect(b,b,EffectKind::AddKeywords(Keywords::of(&[Keyword::Reach])),Duration::EndOfTurn);
    assert!(excepted_blockable(&mut g,a,b));
    put_rule(&mut g,&REFUSE,THEM);
    assert!(!excepted_blockable(&mut g,a,b));
}
#[test]
fn landwalk_exceptions_follow_source_copies_text_control_ability_loss_and_phasing() {
    let (mut g,a,b,_)=position(Keyword::Islandwalk,Some(Subtype::Island),supertype(true,false,false),THEM);
    let source=put_rule(&mut g,&IGNORE_FOREST,THEM);
    assert!(!excepted_blockable(&mut g,a,b));
    cx(&mut g).add_effect(source,source,EffectKind::ChangeText { from:Word::Subtype(Subtype::Forest),to:Word::Subtype(Subtype::Island) },Duration::EndOfTurn);
    assert!(excepted_blockable(&mut g,a,b));
    cx(&mut g).add_effect(source,source,EffectKind::LoseAllAbilities,Duration::EndOfTurn);
    assert!(!excepted_blockable(&mut g,a,b));
    g.state.effects_retain(|_|false);
    let copied=g.cards.id_of(&LIMITED); cx(&mut g).set_copy(source,Copiable::of(copied));
    assert!(excepted_blockable(&mut g,a,b));
    crate::phasing::phase_out(&mut cx(&mut g),&[source],None,false);
    assert!(!excepted_blockable(&mut g,a,b));
    crate::phasing::untap_step(&mut cx(&mut g),THEM);
    assert!(excepted_blockable(&mut g,a,b));
    cx(&mut g).add_effect(source,source,EffectKind::Control(YOU),Duration::EndOfTurn);
    crate::ops::settle_lasting_and_control(&mut cx(&mut g));
    assert!(!excepted_blockable(&mut g,a,b));
}
#[test]
fn declared_blockers_offer_the_pair_permitted_by_a_landwalk_exception() {
    let (mut g,a,b,_)=position(Keyword::Forestwalk,Some(Subtype::Forest),supertype(true,false,false),THEM);
    put_rule(&mut g,&IGNORE_FOREST,THEM);
    g.state.set_attackers(vec![Attacker::new(a,Target::Player(THEM),THEM,TypeSet::NONE)]);
    while !g.state.agenda.is_empty() {g.state.frame_remove(0);}
    g.state.frame_push(Frame::new(FrameKind::BeginStep)); g.run();
    let request=g.pending().expect("declaration of blockers");
    let RequestKind::DeclareBlockers {allowed,..}=&request.kind else {panic!("{:?}",request.kind)};
    assert!(allowed.contains(&(b,a)));
}

/// "This creature can block Elves as though it had reach", the creature type a word of its own text.
fn this_blocks_elves(q: &dyn Query, asker: &Asker, blocker: ObjectId, attacker: ObjectId) -> bool {
    blocker == asker.source && q.chars(attacker).has_subtype(q.words(asker.source).subtype(Subtype::Elf))
}
static REACHES_ELVES: CardDef = CardDef { name: "Elf hunter", blocks_as_though_reach: &[this_blocks_elves], ..CREATURE };

/// "Creatures without flying or reach can't block" (CR 509.1b).
fn only_flying_or_reach(q: &dyn Query, _: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    q.chars(blocker).has(Keyword::Flying) || q.chars(blocker).has(Keyword::Reach)
}
static ONLY_REACH: CardDef = CardDef { name: "Only flying or reach blocks", block_rules: &[only_flying_or_reach], ..IGNORE_FOREST };

/// CR 609.4: a creature that blocks as though it had reach has it for a rule that asks for reach too, whether or not the attacker
/// flies, for that attacker alone, and no other rule is lifted.
#[test]
fn blocking_as_though_with_reach_satisfies_a_rule_that_asks_for_reach() {
    for walk in [Keyword::Flying, Keyword::Vigilance] {
        let (mut g, a, other, _) = position(walk, None, supertype(false, false, false), THEM);
        let hunter = put_rule(&mut g, &REACHES_ELVES, THEM);
        put_rule(&mut g, &ONLY_REACH, YOU);
        assert!(!excepted_blockable(&mut g, a, hunter), "the attacker is no Elf");
        cx(&mut g).add_effect(a, a, EffectKind::AddSubtype(Subtype::Elf), Duration::EndOfTurn);
        assert!(excepted_blockable(&mut g, a, hunter));
        assert!(!excepted_blockable(&mut g, a, other));
        put_rule(&mut g, &REFUSE, YOU);
        assert!(!excepted_blockable(&mut g, a, hunter));
    }
}

/// CR 609.4, 702.9b: blocking as though with reach lifts, of the attacker's own abilities, flying alone, for the creature and the attackers the rule names, while
/// its source has its abilities; the type follows a text change (CR 612.2).
#[test]
fn blocking_as_though_with_reach_lifts_flying_alone_for_the_named_pair() {
    let (mut g, a, other, _) = position(Keyword::Flying, None, supertype(false, false, false), THEM);
    let hunter = put_rule(&mut g, &REACHES_ELVES, THEM);
    assert!(!excepted_blockable(&mut g, a, hunter), "a flying creature that is no Elf");
    cx(&mut g).add_effect(a, a, EffectKind::AddSubtype(Subtype::Elf), Duration::EndOfTurn);
    assert!(excepted_blockable(&mut g, a, hunter));
    assert!(!cx(&mut g).chars(hunter).has(Keyword::Reach), "it gains no reach");
    assert!(!excepted_blockable(&mut g, a, other), "the rule is about its source alone");
    cx(&mut g).add_effect(a, a, EffectKind::AddKeywords(Keywords::of(&[Keyword::Shadow])), Duration::EndOfTurn);
    assert!(!excepted_blockable(&mut g, a, hunter), "shadow still holds");
    cx(&mut g).add_effect(a, a, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Shadow])), Duration::EndOfTurn);
    assert!(excepted_blockable(&mut g, a, hunter));
    let to_goblin = EffectKind::ChangeText { from: Word::Subtype(Subtype::Elf), to: Word::Subtype(Subtype::Goblin) };
    cx(&mut g).add_effect(hunter, hunter, to_goblin, Duration::EndOfTurn);
    assert!(!excepted_blockable(&mut g, a, hunter), "its text names Goblins now");
    cx(&mut g).add_effect(a, a, EffectKind::AddSubtype(Subtype::Goblin), Duration::EndOfTurn);
    assert!(excepted_blockable(&mut g, a, hunter));
    cx(&mut g).add_effect(hunter, hunter, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert!(!excepted_blockable(&mut g, a, hunter), "a source with no abilities allows nothing");
}
