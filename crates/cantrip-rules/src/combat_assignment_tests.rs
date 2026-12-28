//! Rules that change the quantity assigned in combat, without changing power (CR 510.1a, 609.4), and the ability of a
//! creature to assign by toughness, printed or gained (`Keyword::AssignsDamageByToughness`, CR 613.1f).

use cantrip_api::*;
use crate::{Cx, Game, static_rules};

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn itself(_: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    asker.source == creature
}

fn every_creature(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

static NEGATIVE: CardDef = CardDef {
    name: "Assignment Test Negative",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(-2),
    toughness: Some(4),
    ..CardDef::BLANK
};
static ABSOLUTE: CardDef = CardDef {
    name: "Assignment Test Absolute",
    damage_by_absolute_power: &[itself],
    ..NEGATIVE
};
static TOUGHNESS: CardDef = CardDef {
    name: "Assignment Test Toughness",
    types: TypeSet::of(&[CardType::Enchantment]),
    damage_by_toughness: &[every_creature],
    ..CardDef::BLANK
};

fn creatures_you_control(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.controller(creature) == asker.controller
}

static UNBLOCKED: CardDef = CardDef {
    name: "Assignment Test Unblocked",
    types: TypeSet::of(&[CardType::Enchantment]),
    damage_as_though_unblocked: &[creatures_you_control],
    ..CardDef::BLANK
};
static LETHAL_BY_POWER: CardDef = CardDef {
    name: "Assignment Test Lethal By Power",
    types: TypeSet::of(&[CardType::Enchantment]),
    lethal_by_power: &[creatures_you_control],
    ..CardDef::BLANK
};

/// Trample and trample over planeswalkers.
static PAST: CardDef = CardDef {
    name: "Assignment Test Past",
    types: TypeSet::of(&[CardType::Creature]),
    keywords: Keywords::of(&[Keyword::Trample, Keyword::TrampleOverPlaneswalkers]),
    power: Some(7),
    toughness: Some(7),
    ..CardDef::BLANK
};
static TRAMPLER: CardDef = CardDef { name: "Assignment Test Trampler", keywords: Keywords::of(&[Keyword::Trample]), ..PAST };
static WALKER: CardDef = CardDef { name: "Assignment Test Walker", types: TypeSet::of(&[CardType::Planeswalker]), ..CardDef::BLANK };
static WALKING_CREATURE: CardDef = CardDef {
    name: "Assignment Test Walking Creature",
    types: TypeSet::of(&[CardType::Planeswalker, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..CardDef::BLANK
};
static BATTLE: CardDef = CardDef { name: "Assignment Test Battle", types: TypeSet::of(&[CardType::Battle]), ..CardDef::BLANK };

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn table(cards: &[(&'static CardDef, PlayerId)]) -> (Game, Vec<ObjectId>) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&NEGATIVE, &ABSOLUTE, &TOUGHNESS, &UNBLOCKED, &LETHAL_BY_POWER, &PAST, &TRAMPLER, &WALKER, &WALKING_CREATURE, &BATTLE])));
    let mut game = Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let ids = cards.iter().map(|&(def, owner)| {
        let id = game.state.push_obj(Obj::new(table.id_of(def), owner, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    }).collect();
    (game, ids)
}

/// CR 510.1a, 609.4, 107.1b: assignment alone reads negative power as positive; zero and positive power are unchanged.
/// Even the minimum signed power has an exact unsigned magnitude, and an ordinary creature keeps assigning zero.
#[test]
fn absolute_power_assignment_preserves_actual_power_across_the_signed_range() {
    for power in [i32::MIN, -6, -2, 0, 3, i32::MAX] {
        let (mut game, ids) = table(&[(&ABSOLUTE, ME), (&NEGATIVE, ME)]);
        let card = game.cards.id_of(&ABSOLUTE);
        game.state.update_obj(ids[0], |o| o.copy = Some(Copiable::of(card).sized(power, 4)));
        let cx = cx(&mut game);
        assert_eq!(cx.chars(ids[0]).power, Some(power));
        assert_eq!(static_rules::combat_damage_of(&cx, ids[0]), power.unsigned_abs());
        assert_eq!(static_rules::combat_damage_of(&cx, ids[1]), 0);
    }
}

/// CR 707.2, 613.1f, 702.26b: copied static abilities apply, lost abilities do not, and phased-out sources are absent.
#[test]
fn absolute_power_assignment_follows_copies_ability_loss_and_phasing() {
    let (mut game, ids) = table(&[(&NEGATIVE, ME)]);
    let creature = ids[0];
    let card = game.cards.id_of(&ABSOLUTE);
    let mut cx = cx(&mut game);
    cantrip_api::Game::set_copy(&mut cx, creature, Copiable::of(card));
    assert_eq!(static_rules::combat_damage_of(&cx, creature), 2);
    cantrip_api::Game::add_effect(&mut cx, creature, creature, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert_eq!(static_rules::combat_damage_of(&cx, creature), 0);
    cx.st().effects_retain(|_| false);
    crate::phasing::phase_out(&mut cx, &[creature], None, false);
    assert_eq!(static_rules::combat_damage_of(&cx, creature), 0);
    crate::phasing::untap_step(&mut cx, ME);
    assert_eq!(static_rules::combat_damage_of(&cx, creature), 2);
    assert_eq!(cx.chars(creature).power, Some(-2));
}

/// CR 609.4: the power exception has no effect when another rule assigns damage using toughness. Negative toughness
/// still assigns zero rather than being made positive by a rule about power.
#[test]
fn assignment_by_toughness_ignores_the_exception_about_power() {
    let (mut game, ids) = table(&[(&ABSOLUTE, ME), (&TOUGHNESS, ME)]);
    let card = game.cards.id_of(&ABSOLUTE);
    assert_eq!(static_rules::combat_damage_of(&cx(&mut game), ids[0]), 4);
    game.state.update_obj(ids[0], |o| o.copy = Some(Copiable::of(card).sized(-2, -3)));
    assert_eq!(static_rules::combat_damage_of(&cx(&mut game), ids[0]), 0);
    cantrip_api::Game::add_effect(&mut cx(&mut game), ids[1], ids[1], EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert_eq!(static_rules::combat_damage_of(&cx(&mut game), ids[0]), 2);
}

/// CR 510.1a-d: the same assignment rule applies unblocked, blocked and blocking, while an ordinary creature with
/// negative power deals no combat damage. No assignment changes the power that a later effect reads.
#[test]
fn absolute_power_is_used_for_unblocked_attackers_blocked_attackers_and_blockers() {
    for arrangement in 0..3 {
        let blocking = arrangement == 2;
        let (mut game, ids) = table(&[(&ABSOLUTE, if blocking { THEM } else { ME }), (&NEGATIVE, if blocking { ME } else { THEM })]);
        let [absolute, normal] = ids[..] else { unreachable!() };
        let attacker = if blocking { normal } else { absolute };
        let blocker = if blocking { absolute } else { normal };
        game.state.set_attackers(vec![Attacker { blocked: arrangement > 0, ..Attacker::new(attacker, Target::Player(THEM), THEM, TypeSet::NONE) }]);
        if arrangement > 0 {
            game.state.set_blocks(vec![Block { blocker, attacker, first_strike: false }]);
        }
        game.state.update_turn(|t| t.set_step(Step::CombatDamage));
        crate::turn::begin_step(&mut cx(&mut game)).expect("no assignment choice");
        assert_eq!(game.state.player(THEM).life, if arrangement == 0 { 18 } else { 20 });
        assert_eq!(game.state.obj(normal).damage, if arrangement == 0 { 0 } else { 2 });
        assert_eq!(game.state.obj(absolute).damage, 0);
        assert_eq!(cx(&mut game).chars(absolute).power, Some(-2));
    }
}

/// CR 510.1a, 704.5g: the minimum signed power assigns 2,147,483,648 damage, which is lethal to a positive-toughness blocker.
/// Marked damage must not become negative when the next state-based check compares it with toughness.
#[test]
fn minimum_signed_power_deals_its_exact_magnitude_and_destroys_its_blocker() {
    let (mut game, ids) = table(&[(&ABSOLUTE, ME), (&NEGATIVE, THEM)]);
    let [attacker, blocker] = ids[..] else { unreachable!() };
    let card = game.cards.id_of(&ABSOLUTE);
    game.state.update_obj(attacker, |o| o.copy = Some(Copiable::of(card).sized(i32::MIN, 4)));
    game.state.set_attackers(vec![Attacker { blocked: true, ..Attacker::new(attacker, Target::Player(THEM), THEM, TypeSet::NONE) }]);
    game.state.set_blocks(vec![Block { blocker, attacker, first_strike: false }]);
    game.state.update_turn(|t| t.set_step(Step::CombatDamage));
    crate::turn::begin_step(&mut cx(&mut game)).expect("no assignment choice");
    assert_eq!(game.state.obj(blocker).damage, 2_147_483_648);
    assert_eq!(cx(&mut game).chars(attacker).power, Some(i32::MIN));
    crate::settle::state_based_actions_alone(&mut cx(&mut game)).expect("no choices");
    assert!(!crate::live(&game.state, blocker));
    assert!(crate::live(&game.state, attacker));
    let graveyard = game.state.zone(Zone::graveyard(THEM));
    assert_eq!(graveyard.len(), 1);
    assert_eq!(game.state.obj(graveyard[0]).card, game.cards.id_of(&NEGATIVE));
}

/// CR 702.19b: an indestructible blocker already marked with at least 32,768 damage needs zero more assigned as lethal.
/// The assignment prompt and actual trample damage use that exact subtraction up to u32::MAX, even with deathtouch;
/// with no marked damage, deathtouch needs one instead.
#[test]
fn trample_accounts_for_large_marked_damage_and_deathtouch_without_signed_narrowing() {
    for (marked, deathtouch, to_blocker) in [(32768, false, 0), (u32::MAX, false, 0), (32768, true, 0), (u32::MAX, true, 0), (0, true, 1)] {
        let (mut game, ids) = table(&[(&ABSOLUTE, ME), (&NEGATIVE, THEM)]);
        let [attacker, blocker] = ids[..] else { unreachable!() };
        cantrip_api::Game::add_effect(&mut cx(&mut game), attacker, attacker, EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample])), Duration::EndOfTurn);
        if deathtouch {
            cantrip_api::Game::add_effect(&mut cx(&mut game), attacker, attacker, EffectKind::AddKeywords(Keywords::of(&[Keyword::Deathtouch])), Duration::EndOfTurn);
        }
        cantrip_api::Game::add_effect(&mut cx(&mut game), blocker, blocker, EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::EndOfTurn);
        game.state.update_obj(blocker, |o| o.damage = marked);
        game.state.set_attackers(vec![Attacker { blocked: true, ..Attacker::new(attacker, Target::Player(THEM), THEM, TypeSet::NONE) }]);
        game.state.set_blocks(vec![Block { blocker, attacker, first_strike: false }]);
        game.state.update_turn(|t| t.set_step(Step::CombatDamage));
        let frame = game.state.agenda.len();
        game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::BeginStep));
        let mut cx = cx(&mut game);
        cx.frame = frame;
        assert!(matches!(crate::turn::begin_step(&mut cx), Err(crate::Stop::Suspend)));
        let request = cx.s().agenda[frame].pending.clone().expect("a combat assignment");
        let RequestKind::AssignCombatDamage { divisions } = &request.kind else { panic!("combat assignment expected") };
        assert_eq!(divisions.len(), 1);
        assert_eq!(divisions[0].lethal, [to_blocker]);
        assert_eq!(divisions[0].suggested, [to_blocker]);
        assert_eq!(divisions[0].suggested_to_defender, 2 - to_blocker);
        let answer = Answer::Shares(DamageDivision::suggested_shares(divisions));
        crate::check_answer(cx.g, &request, &answer).expect("all damage past an already lethally marked blocker is legal");
        cx.st().update_frame(frame, |f| {
            f.pending = None;
            f.answers.push((None, answer));
        });
        crate::turn::begin_step(&mut cx).expect("the assignment was answered");
        assert_eq!(cx.s().player(THEM).life, 18 + to_blocker as i32);
        assert_eq!(cx.s().obj(blocker).damage, marked + to_blocker);
        crate::settle::state_based_actions_alone(&mut cx).expect("no choices");
        assert!(crate::live(cx.s(), blocker));
    }
}

/// "This creature assigns combat damage equal to its toughness rather than its power", to give.
const BY_TOUGHNESS: Keywords = Keywords::of(&[Keyword::AssignsDamageByToughness]);

fn gains() -> EffectKind {
    EffectKind::AddKeywords(BY_TOUGHNESS)
}

fn creatures(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature)
}

fn everything(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, _: &Chars) -> bool {
    true
}

fn give_by_toughness(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = Keywords(chars.keywords.0 | BY_TOUGHNESS.0);
}

fn set_plains(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.set_land_subtypes(SubtypeSet::of(&[Subtype::Plains]));
}

/// A creature with no such ability of its own.
static PLAIN: CardDef = CardDef {
    name: "Assignment Test Plain",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(3),
    ..CardDef::BLANK
};
/// One that prints the ability.
static PRINTED: CardDef = CardDef { name: "Assignment Test Printed", keywords: BY_TOUGHNESS, ..PLAIN };
/// A land creature that prints it, whose rules text a land type can take (CR 305.7).
static PRINTED_LAND: CardDef = CardDef { name: "Assignment Test Printed Land", types: TypeSet::of(&[CardType::Land, CardType::Creature]), ..PRINTED };
static STRIPPER: CardDef = CardDef {
    name: "Assignment Test Stripper",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[loses_all_abilities(creatures, "All creatures lose all abilities.")],
    ..CardDef::BLANK
};
static GIVER: CardDef = CardDef {
    name: "Assignment Test Giver",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, creatures, give_by_toughness, "All creatures have \"This creature assigns combat damage equal to its toughness rather than its power.\"")],
    ..CardDef::BLANK
};
static LAND_SETTER: CardDef = CardDef {
    name: "Assignment Test Land Setter",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[sets_land_subtypes(everything, set_plains, "All lands are Plains.")],
    ..CardDef::BLANK
};

fn gaining_game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PLAIN, &PRINTED, &PRINTED_LAND, &STRIPPER, &GIVER, &LAND_SETTER, &ABSOLUTE, &TOUGHNESS])));
    Game::new(table, &crate::Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() })
}

/// `def` enters now, under `owner`, with a timestamp of its own.
fn enter(game: &mut Game, def: &'static CardDef, owner: PlayerId) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), owner, Zone::BATTLEFIELD));
    let entered = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = entered);
    game.state.zone_push(Zone::BATTLEFIELD, id);
    if !def.statics.is_empty() {
        game.state.see_statics();
    }
    id
}

fn effect(game: &mut Game, on: ObjectId, kind: EffectKind) {
    cantrip_api::Game::add_effect(&mut cx(game), on, on, kind, Duration::EndOfTurn);
}

fn assigned(game: &mut Game, creature: ObjectId) -> u32 {
    static_rules::combat_damage_of(&cx(game), creature)
}

fn cleanup(game: &mut Game) {
    game.state.update_turn(|t| t.set_step(Step::Cleanup));
    crate::turn::begin_step(&mut cx(game)).expect("nothing to choose");
}

/// Streetwise Negotiator's rulings, CR 510.1a: the creature that gains the ability assigns its toughness, and no other
/// creature does. Its power is what it was, and at cleanup the ability ends with its effect (CR 514.2).
#[test]
fn a_gained_ability_assigns_toughness_changes_no_power_and_ends_with_its_duration() {
    let mut game = gaining_game();
    let gainer = enter(&mut game, &PLAIN, ME);
    let other = enter(&mut game, &PLAIN, ME);
    assert_eq!(assigned(&mut game, gainer), 1);
    effect(&mut game, gainer, gains());
    assert_eq!(assigned(&mut game, gainer), 3);
    assert_eq!(assigned(&mut game, other), 1, "only the creature that gained it");
    assert_eq!(cx(&mut game).chars(gainer).power, Some(1));
    cleanup(&mut game);
    assert_eq!(assigned(&mut game, gainer), 1, "it ended with the turn");
}

/// CR 510.1a: unlike "with toughness greater than its power", the ability has no such condition: a greater power goes
/// unused, and a toughness of 0 or less assigns nothing.
#[test]
fn a_gained_ability_reads_toughness_whatever_it_is() {
    for (power, toughness, damage) in [(5, 2, 2), (5, 0, 0), (5, -2, 0), (-2, 3, 3)] {
        let mut game = gaining_game();
        let creature = enter(&mut game, &PLAIN, ME);
        let card = game.cards.id_of(&PLAIN);
        game.state.update_obj(creature, |o| o.copy = Some(Copiable::of(card).sized(power, toughness)));
        effect(&mut game, creature, gains());
        assert_eq!(assigned(&mut game, creature), damage, "{power}/{toughness}");
    }
}

/// CR 613.1f, 613.7: abilities come and go in layer 6 in timestamp order. A grant before a loss is taken and a grant after
/// it is kept, whether a resolved effect or a static ability makes the loss.
#[test]
fn a_gained_ability_follows_the_timestamp_order_of_losing_all_abilities() {
    let mut game = gaining_game();
    let creature = enter(&mut game, &PLAIN, ME);
    effect(&mut game, creature, gains());
    effect(&mut game, creature, EffectKind::LoseAllAbilities);
    assert_eq!(assigned(&mut game, creature), 1, "granted, then lost");
    effect(&mut game, creature, gains());
    assert_eq!(assigned(&mut game, creature), 3, "granted again after the loss");

    let mut game = gaining_game();
    let creature = enter(&mut game, &PLAIN, ME);
    effect(&mut game, creature, gains());
    enter(&mut game, &STRIPPER, THEM);
    assert_eq!(assigned(&mut game, creature), 1, "granted, then a static ability took it");

    let mut game = gaining_game();
    let creature = enter(&mut game, &PLAIN, ME);
    enter(&mut game, &STRIPPER, THEM);
    effect(&mut game, creature, gains());
    assert_eq!(assigned(&mut game, creature), 3, "a grant timestamped after the static ability is kept");
}

/// "You may have this creature assign its combat damage as though it weren't blocked", gained (CR 510.1b-c, 609.4, 613.1f): only the
/// creature that gained it may, losing all abilities later takes it, and it ends with its effect (CR 514.2).
#[test]
fn a_gained_choice_to_assign_as_though_unblocked_is_an_ability_of_the_creature() {
    let gained = EffectKind::AddKeywords(Keywords::of(&[Keyword::MayAssignDamageAsThoughUnblocked]));
    let mut game = gaining_game();
    let gainer = enter(&mut game, &PLAIN, ME);
    let other = enter(&mut game, &PLAIN, ME);
    let may = |game: &mut Game, id| static_rules::may_assign_as_though_unblocked(&cx(game), id);
    assert!(!may(&mut game, gainer));
    effect(&mut game, gainer, gained);
    assert!(may(&mut game, gainer));
    assert!(!may(&mut game, other), "only the creature that gained it");
    cleanup(&mut game);
    assert!(!may(&mut game, gainer), "it ended with the turn");
    effect(&mut game, gainer, gained);
    effect(&mut game, gainer, EffectKind::LoseAllAbilities);
    assert!(!may(&mut game, gainer), "granted, then lost");
}

/// CR 613.1f, 613.7: the same ability given by a static ability is in timestamp order with a loss, and is gone while its
/// giver has no abilities.
#[test]
fn an_ability_a_static_ability_gives_goes_with_a_later_loss_and_with_its_giver() {
    let mut game = gaining_game();
    let creature = enter(&mut game, &PLAIN, ME);
    let giver = enter(&mut game, &GIVER, ME);
    assert_eq!(assigned(&mut game, creature), 3);
    effect(&mut game, giver, EffectKind::LoseAllAbilities);
    assert_eq!(assigned(&mut game, creature), 1, "the giver has no abilities");

    let mut game = gaining_game();
    let creature = enter(&mut game, &PLAIN, ME);
    enter(&mut game, &GIVER, ME);
    effect(&mut game, creature, EffectKind::LoseAllAbilities);
    assert_eq!(assigned(&mut game, creature), 1, "lost after the giver's timestamp");

    let mut game = gaining_game();
    let creature = enter(&mut game, &PLAIN, ME);
    enter(&mut game, &STRIPPER, THEM);
    enter(&mut game, &GIVER, ME);
    assert_eq!(assigned(&mut game, creature), 3, "the giver is newer than the static loss");
}

/// CR 613.1f, 613.7: a creature's printed ability goes with its other abilities, by an effect or by a static ability; a
/// grant timestamped after the loss gives it the ability again, and only that grant holds it there.
#[test]
fn a_printed_ability_goes_with_a_loss_and_a_later_grant_is_kept() {
    let mut game = gaining_game();
    let printed = enter(&mut game, &PRINTED, ME);
    assert_eq!(assigned(&mut game, printed), 3);
    effect(&mut game, printed, EffectKind::LoseAllAbilities);
    assert_eq!(assigned(&mut game, printed), 1, "printed, then lost");
    effect(&mut game, printed, gains());
    assert_eq!(assigned(&mut game, printed), 3, "granted after the loss");
    cleanup(&mut game);
    assert_eq!(assigned(&mut game, printed), 3, "both ended: it has its printed ability again");

    let mut game = gaining_game();
    let printed = enter(&mut game, &PRINTED, ME);
    enter(&mut game, &STRIPPER, THEM);
    assert_eq!(assigned(&mut game, printed), 1, "a static ability took it");
    effect(&mut game, printed, gains());
    assert_eq!(assigned(&mut game, printed), 3, "granted after the static ability");
    cleanup(&mut game);
    assert_eq!(assigned(&mut game, printed), 1, "the grant ended, and the static ability still takes the printed one");
}

/// CR 305.7, 613.1d-f: a land type set in layer 4 takes what the land's rules text gives it, and an ability granted in layer
/// 6 comes after it whatever the timestamps say.
#[test]
fn a_land_type_takes_the_printed_ability_and_never_a_grant() {
    let mut game = gaining_game();
    let land = enter(&mut game, &PRINTED_LAND, ME);
    assert_eq!(assigned(&mut game, land), 3);
    enter(&mut game, &LAND_SETTER, THEM);
    assert_eq!(assigned(&mut game, land), 1, "the land type took the printed ability");

    let mut game = gaining_game();
    let land = enter(&mut game, &PRINTED_LAND, ME);
    effect(&mut game, land, gains());
    enter(&mut game, &LAND_SETTER, THEM);
    assert_eq!(assigned(&mut game, land), 3, "the grant is older than the land type, and stays");
}

/// CR 707.2, 613.1f: a copy has what its copiable values print, and nothing its original gained.
#[test]
fn a_copy_has_the_printed_ability_and_never_a_gained_one() {
    let mut game = gaining_game();
    let original = enter(&mut game, &PLAIN, ME);
    effect(&mut game, original, gains());
    let copy = enter(&mut game, &PLAIN, ME);
    let card = game.cards.id_of(&PLAIN);
    cantrip_api::Game::set_copy(&mut cx(&mut game), copy, Copiable::of(card));
    assert_eq!(assigned(&mut game, copy), 1, "a grant is no copiable value");
    let printed = game.cards.id_of(&PRINTED);
    cantrip_api::Game::set_copy(&mut cx(&mut game), copy, Copiable::of(printed));
    assert_eq!(assigned(&mut game, copy), 3, "what it copies prints the ability");
}

/// CR 510.1a-d: the gained ability is read unblocked, blocked and blocking, and the creature's power is unchanged.
#[test]
fn a_gained_ability_is_used_for_unblocked_attackers_blocked_attackers_and_blockers() {
    for arrangement in 0..3 {
        let blocking = arrangement == 2;
        let mut game = gaining_game();
        let gainer = enter(&mut game, &PLAIN, if blocking { THEM } else { ME });
        let other = enter(&mut game, &PLAIN, if blocking { ME } else { THEM });
        effect(&mut game, gainer, gains());
        let (attacker, blocker) = if blocking { (other, gainer) } else { (gainer, other) };
        game.state.set_attackers(vec![Attacker { blocked: arrangement > 0, ..Attacker::new(attacker, Target::Player(THEM), THEM, TypeSet::NONE) }]);
        if arrangement > 0 {
            game.state.set_blocks(vec![Block { blocker, attacker, first_strike: false }]);
        }
        game.state.update_turn(|t| t.set_step(Step::CombatDamage));
        crate::turn::begin_step(&mut cx(&mut game)).expect("no assignment choice");
        assert_eq!(game.state.player(THEM).life, if arrangement == 0 { 17 } else { 20 });
        assert_eq!(game.state.obj(other).damage, if arrangement == 0 { 0 } else { 3 });
        assert_eq!(game.state.obj(gainer).damage, if arrangement == 0 { 0 } else { 1 });
        assert_eq!(cx(&mut game).chars(gainer).power, Some(1));
    }
}

/// Streetwise Negotiator's ruling: "if [it] fights, it uses its actual power to determine how much damage it deals".
#[test]
fn a_creature_that_gained_the_ability_fights_with_its_power() {
    let mut game = gaining_game();
    let gainer = enter(&mut game, &PLAIN, ME);
    let other = enter(&mut game, &PLAIN, THEM);
    effect(&mut game, gainer, gains());
    cantrip_api::Game::fight(&mut cx(&mut game), gainer, other);
    assert_eq!(game.state.obj(other).damage, 1);
    assert_eq!(game.state.obj(gainer).damage, 1);
}

/// Fights at the same time (CR 701.14a, 120.2): a creature in two of them deals its power in each, though the -1/-1 counters the wither
/// of the first would leave shrink it; both are recorded before any damage, and a pair with no creature on one side doesn't fight
/// (CR 701.14b).
#[test]
fn fights_at_the_same_time_deal_the_power_each_creature_had() {
    let mut game = gaining_game();
    let [mine, first, second] = [ME, THEM, THEM].map(|owner| enter(&mut game, &PLAIN, owner));
    let enchantment = enter(&mut game, &TOUGHNESS, THEM);
    effect(&mut game, first, EffectKind::AddKeywords(Keywords::of(&[Keyword::Wither])));
    cantrip_api::Game::fight_together(&mut cx(&mut game), &[(mine, first), (enchantment, mine), (mine, second)]);
    assert_eq!([mine, first, second].map(|id| game.state.obj(id).damage), [1, 1, 1]);
    assert_eq!(game.state.obj(mine).counters(CounterKind::MinusOne), 1);
    let events: Vec<bool> = game.log.iter().filter(|r| matches!(r.event, Event::Fought { .. } | Event::Damage { .. })).map(|r| matches!(r.event, Event::Fought { .. })).collect();
    assert_eq!(events[..5], [true, true, true, true, false]);
}

/// `attacker` attacks `THEM`, blocked by `blockers`, and the combat damage step is next.
fn blocked_by(game: &mut Game, attacker: ObjectId, blockers: &[ObjectId]) {
    game.state.set_attackers(vec![Attacker { blocked: true, ..Attacker::new(attacker, Target::Player(THEM), THEM, TypeSet::NONE) }]);
    game.state.set_blocks(blockers.iter().map(|&blocker| Block { blocker, attacker, first_strike: false }).collect());
    game.state.update_turn(|t| t.set_step(Step::CombatDamage));
}

/// The combat damage step with one division to make: the division it asks for, made as the engine suggests and dealt.
fn deal_the_suggested_division(game: &mut Game) -> DamageDivision {
    let frame = game.state.agenda.len();
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::BeginStep));
    let mut cx = cx(game);
    cx.frame = frame;
    assert!(matches!(crate::turn::begin_step(&mut cx), Err(crate::Stop::Suspend)));
    let request = cx.s().agenda[frame].pending.clone().expect("a combat assignment");
    let RequestKind::AssignCombatDamage { divisions } = &request.kind else { panic!("combat assignment expected") };
    assert_eq!(divisions.len(), 1);
    let answer = Answer::Shares(DamageDivision::suggested_shares(divisions));
    crate::check_answer(cx.g, &request, &answer).expect("the suggested division is legal");
    cx.st().update_frame(frame, |f| {
        f.pending = None;
        f.answers.push((None, answer));
    });
    crate::turn::begin_step(&mut cx).expect("the assignment was answered");
    divisions[0].clone()
}

/// CR 702.19b, 702.2b: trample divides the toughness it assigns, not its power: with lethal already marked but for 1, or with
/// deathtouch making 1 lethal, what is left of 3 reaches the player, where a power of 1 would have no division at all.
#[test]
fn trample_and_deathtouch_divide_the_toughness_assigned() {
    for deathtouch in [false, true] {
        let mut game = gaining_game();
        let gainer = enter(&mut game, &PLAIN, ME);
        let blocker = enter(&mut game, &PLAIN, THEM);
        effect(&mut game, gainer, gains());
        effect(&mut game, gainer, EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample])));
        if deathtouch {
            effect(&mut game, gainer, EffectKind::AddKeywords(Keywords::of(&[Keyword::Deathtouch])));
        } else {
            game.state.update_obj(blocker, |o| o.damage = 2);
        }
        blocked_by(&mut game, gainer, &[blocker]);
        let division = deal_the_suggested_division(&mut game);
        assert_eq!(division.damage, 3);
        assert_eq!(division.lethal, [1]);
        assert_eq!((division.suggested.as_slice(), division.suggested_to_defender), ([1].as_slice(), 2));
        assert_eq!(game.state.player(THEM).life, 18);
    }
}

/// CR 510.1c: blocked by two creatures it divides its toughness among them, and each of them deals its own power back.
#[test]
fn multiple_blockers_share_the_toughness_assigned() {
    let mut game = gaining_game();
    let gainer = enter(&mut game, &PLAIN, ME);
    let (first, second) = (enter(&mut game, &PLAIN, THEM), enter(&mut game, &PLAIN, THEM));
    effect(&mut game, gainer, gains());
    blocked_by(&mut game, gainer, &[first, second]);
    let division = deal_the_suggested_division(&mut game);
    assert_eq!(division.damage, 3);
    assert_eq!(division.lethal, [3, 3]);
    assert_eq!(game.state.obj(first).damage + game.state.obj(second).damage, 3);
    assert_eq!(game.state.obj(gainer).damage, 2);
}

/// CR 702.4b, 702.7b, 510.1a: each combat damage step reads the toughness it has then: double strike assigns in both steps, a
/// greater toughness the second time, and first strike in the first alone.
#[test]
fn each_combat_damage_step_reads_toughness_for_double_and_first_strike() {
    for (strike, life) in [(Keyword::DoubleStrike, 12), (Keyword::FirstStrike, 17)] {
        let mut game = gaining_game();
        let gainer = enter(&mut game, &PLAIN, ME);
        effect(&mut game, gainer, gains());
        effect(&mut game, gainer, EffectKind::AddKeywords(Keywords::of(&[strike])));
        game.state.set_attackers(vec![Attacker::new(gainer, Target::Player(THEM), THEM, TypeSet::NONE)]);
        game.state.update_turn(|t| t.set_step(Step::CombatDamage));
        crate::turn::begin_step(&mut cx(&mut game)).expect("no assignment choice");
        assert_eq!(game.state.player(THEM).life, 17);
        let card = game.cards.id_of(&PLAIN);
        game.state.update_obj(gainer, |o| o.copy = Some(Copiable::of(card).sized(1, 5)));
        crate::turn::begin_step(&mut cx(&mut game)).expect("no assignment choice");
        assert_eq!(game.state.player(THEM).life, life);
    }
}

/// CR 510.1a, 609.4: the ability has no condition, so The Kingpin of Crime's "with toughness greater than their power" does not
/// hold it back, and it says toughness where Loot, the Anomaly's rule says its negative power's magnitude. When the ability is
/// lost, what another permanent or an effect says goes on being read (CR 613.1f).
#[test]
fn the_ability_beside_the_other_assignment_rules() {
    let sized = |game: &mut Game, id: ObjectId, def: &'static CardDef, power, toughness| {
        let card = game.cards.id_of(def);
        game.state.update_obj(id, |o| o.copy = Some(Copiable::of(card).sized(power, toughness)));
    };
    let mut game = gaining_game();
    let creature = enter(&mut game, &PLAIN, ME);
    sized(&mut game, creature, &PLAIN, 5, 2);
    cantrip_api::Game::add_player_effect(&mut cx(&mut game), ME, creature, EffectKind::CreaturesAssignDamageByToughness, Duration::EndOfTurn);
    assert_eq!(assigned(&mut game, creature), 5, "the effect's own condition does not hold");
    effect(&mut game, creature, gains());
    assert_eq!(assigned(&mut game, creature), 2, "the ability has no such condition");

    let mut game = gaining_game();
    let creature = enter(&mut game, &ABSOLUTE, ME);
    assert_eq!(assigned(&mut game, creature), 2, "negative power's magnitude");
    effect(&mut game, creature, gains());
    assert_eq!(assigned(&mut game, creature), 4, "toughness, never the exception about power");

    let mut game = gaining_game();
    let creature = enter(&mut game, &PLAIN, ME);
    effect(&mut game, creature, gains());
    effect(&mut game, creature, EffectKind::LoseAllAbilities);
    cantrip_api::Game::add_player_effect(&mut cx(&mut game), ME, creature, EffectKind::CreaturesAssignDamageByToughness, Duration::EndOfTurn);
    assert_eq!(assigned(&mut game, creature), 3, "an effect about the player, which the loss does not take");

    let mut game = gaining_game();
    let creature = enter(&mut game, &PLAIN, ME);
    effect(&mut game, creature, gains());
    effect(&mut game, creature, EffectKind::LoseAllAbilities);
    enter(&mut game, &TOUGHNESS, ME);
    assert_eq!(assigned(&mut game, creature), 3, "another permanent's rule, which the loss does not take");
}


/// CR 510.1: no assignment, rather than prevention, for unblocked/blocked attackers and blockers. It remains a
/// recipient of the other creature's damage and retains its actual power. A noncombat damage instruction still works.
#[test]
fn a_resolved_no_assignment_rule_skips_only_that_creatures_combat_damage() {
    for arrangement in 0..3 {
        let blocking=arrangement==2;
        let (mut g,ids)=table(&[(&ABSOLUTE,if blocking {THEM}else{ME}),(&NEGATIVE,if blocking {ME}else{THEM})]);
        let [silent,normal]=ids[..] else {unreachable!()};
        for id in [silent,normal] {let card=g.state.obj(id).card;g.state.update_obj(id,|o|o.copy=Some(Copiable::of(card).sized(3,6)));}
        let attacker=if blocking {normal}else{silent};let blocker=if blocking {silent}else{normal};
        cantrip_api::Game::add_effect(&mut cx(&mut g),silent,silent,EffectKind::NoCombatDamageAssignment,Duration::EndOfTurn);
        // Losing abilities does not remove a rule made by the earlier effect (CR 613.1f, 611.2c).
        cantrip_api::Game::add_effect(&mut cx(&mut g),silent,silent,EffectKind::LoseAllAbilities,Duration::EndOfTurn);
        g.state.set_attackers(vec![Attacker {blocked:arrangement>0,..Attacker::new(attacker,Target::Player(THEM),THEM,TypeSet::NONE)}]);
        if arrangement>0 {g.state.set_blocks(vec![Block {blocker,attacker,first_strike:false}]);}
        g.state.update_turn(|t|t.set_step(Step::CombatDamage));
        crate::turn::begin_step(&mut cx(&mut g)).unwrap();
        assert_eq!(g.state.player(THEM).life,20);
        assert_eq!(g.state.obj(normal).damage,0);assert_eq!(g.state.obj(silent).damage,if arrangement>0 {3}else{0});
        assert!(g.log.iter().all(|r| !matches!(r.event,Event::Damage {source,..} if source==silent)));
        assert_eq!(g.chars(silent).power,Some(3));
        let mut cx=cx(&mut g);cx.doer=Some(if blocking {THEM}else{ME});
        cantrip_api::Game::damage(&mut cx,silent,Target::Player(if blocking {ME}else{THEM}),1);
        assert_eq!(cx.s().player(if blocking {ME}else{THEM}).life,19);
    }
}

/// CR 510.4: a double striker still creates the first-strike step, but assigns nothing in either damage step.
#[test]
fn no_assignment_does_not_erase_first_strike_and_ends_with_its_effect() {
    let (mut g,ids)=table(&[(&ABSOLUTE,ME)]);let silent=ids[0];
    cantrip_api::Game::add_effect(&mut cx(&mut g),silent,silent,EffectKind::AddKeywords(Keywords::of(&[Keyword::DoubleStrike])),Duration::EndOfTurn);
    let mark=g.state.mark();let before=crate::loops::position(&g.state);
    cantrip_api::Game::add_effect(&mut cx(&mut g),silent,silent,EffectKind::NoCombatDamageAssignment,Duration::EndOfTurn);
    assert_ne!(before,crate::loops::position(&g.state));
    g.state.set_attackers(vec![Attacker::new(silent,Target::Player(THEM),THEM,TypeSet::NONE)]);
    g.state.update_turn(|t|t.set_step(Step::CombatDamage));
    crate::turn::begin_step(&mut cx(&mut g)).unwrap();assert_eq!(g.state.turn.damage_round,1);assert_eq!(g.state.player(THEM).life,20);
    crate::turn::begin_step(&mut cx(&mut g)).unwrap();assert_eq!(g.state.turn.damage_round,2);assert_eq!(g.state.player(THEM).life,20);
    g.state.rollback(mark);assert_eq!(before,crate::loops::position(&g.state));
    g.state.set_attackers(vec![Attacker::new(silent,Target::Player(THEM),THEM,TypeSet::NONE)]);
    g.state.update_turn(|t|t.set_step(Step::CombatDamage));
    crate::turn::begin_step(&mut cx(&mut g)).unwrap();assert_eq!(g.state.player(THEM).life,18);
}

/// CR 510.1, 101.4b: the active player announces how their attackers assign combat damage first, and the defending player, whose
/// blocker blocks two of them, knows it as they divide its own.
#[test]
fn the_defending_player_knows_how_the_attackers_damage_is_divided() {
    let mut game = gaining_game();
    let [one, two] = [ME, ME].map(|p| enter(&mut game, &PLAIN, p));
    let [both, other] = [THEM, THEM].map(|p| enter(&mut game, &PLAIN, p));
    for id in [one, both] {
        effect(&mut game, id, EffectKind::Pump(2, 0));
    }
    game.state.set_attackers([one, two].map(|id| Attacker { blocked: true, ..Attacker::new(id, Target::Player(THEM), THEM, TypeSet::NONE) }).to_vec());
    game.state.set_blocks([(both, one), (other, one), (both, two)].map(|(blocker, attacker)| Block { blocker, attacker, first_strike: false }).to_vec());
    game.state.update_turn(|t| t.set_step(Step::CombatDamage));
    let frame = game.state.agenda.len();
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::BeginStep));
    let ask = |game: &mut Game| {
        let mut cx = cx(game);
        cx.frame = frame;
        assert!(matches!(crate::turn::begin_step(&mut cx), Err(crate::Stop::Suspend)));
        let chose: Vec<_> = game.log.iter().filter_map(|r| match r.event { Event::Chose { player, source, choice, .. } => Some((player, source, choice)), _ => None }).collect();
        (game.state.agenda[frame].pending.clone().expect("a combat assignment"), chose)
    };
    let mut first = game.clone();
    let (request, chose) = ask(&mut first);
    assert_eq!((request.player, &chose[..]), (ME, &[][..]));
    let total = crate::static_rules::combat_damage_of(&cx(&mut game), one);
    let answer = Answer::Shares(vec![(one, Some(both), 1), (one, Some(other), total - 1)]);
    crate::check_answer(&first, &request, &answer).expect("a legal division");
    game.state.update_frame(frame, |f| f.answers.push((Some(ME), answer)));
    let (request, chose) = ask(&mut game);
    assert_eq!(request.player, THEM);
    let share = |to, n| [(ME, one, ChoiceMade::Object(to)), (ME, one, ChoiceMade::Number(n))];
    assert_eq!(chose, [share(both, 1), share(other, total - 1)].concat());
}

/// The combat damage step with `answers` given in turn: each question asked, with the player it was asked of.
fn deal_answering(game: &mut Game, answers: &[Answer]) -> Vec<(PlayerId, RequestKind)> {
    let frame = game.state.agenda.len();
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::BeginStep));
    let mut cx = cx(game);
    cx.frame = frame;
    let mut asked = Vec::new();
    for answer in answers {
        cx.cursor = 0;
        assert!(matches!(crate::turn::begin_step(&mut cx), Err(crate::Stop::Suspend)));
        let request = cx.s().agenda[frame].pending.clone().expect("a question");
        crate::check_answer(cx.g, &request, answer).expect("a legal answer");
        asked.push((request.player, request.kind.clone()));
        cx.st().update_frame(frame, |f| {
            f.pending = None;
            f.answers.push((None, answer.clone()));
        });
    }
    cx.cursor = 0;
    crate::turn::begin_step(&mut cx).expect("every question was answered");
    asked
}

/// CR 510.1b-c, 609.4: a blocked creature whose controller so chooses assigns all of its combat damage to what it attacks, with
/// one blocker, several (no division is asked) or none left; its blockers deal it theirs, and it stays blocked. Declined, it
/// assigns as a blocked creature does.
#[test]
fn a_blocked_creature_may_assign_as_though_it_were_not_blocked() {
    for blockers in 0..3 {
        for yes in [true, false] {
            let (mut game, ids) = table(&[(&UNBLOCKED, ME), (&ABSOLUTE, ME), (&ABSOLUTE, THEM), (&ABSOLUTE, THEM)]);
            blocked_by(&mut game, ids[1], &ids[2..2 + blockers]);
            let mut answers = vec![if yes { Answer::Yes } else { Answer::No }];
            if blockers == 2 && !yes {
                answers.push(Answer::Shares(vec![(ids[1], Some(ids[2]), 1), (ids[1], Some(ids[3]), 1)]));
            }
            let asked = deal_answering(&mut game, &answers);
            assert!(matches!(asked[0], (ME, RequestKind::May { source, .. }) if source == ids[1]));
            assert_eq!(game.state.player(THEM).life, if yes { 18 } else { 20 });
            let to_blockers: u32 = ids[2..].iter().map(|&b| game.state.obj(b).damage).sum();
            assert_eq!(to_blockers, if yes || blockers == 0 { 0 } else { 2 });
            assert_eq!(game.state.obj(ids[1]).damage, 2 * blockers as u32);
            assert!(game.state.attackers[0].blocked);
        }
    }
}

/// CR 510.1a-b, 613.1f: the choice is for each creature the rule selects and is asked of no other: not of an unblocked one, one
/// with no damage to assign, another player's, or once what it attacks is gone or the source has lost its abilities.
#[test]
fn the_choice_to_assign_as_though_unblocked_is_for_each_creature_it_changes() {
    let (mut game, ids) = table(&[(&UNBLOCKED, ME), (&ABSOLUTE, ME), (&ABSOLUTE, ME), (&NEGATIVE, ME), (&ABSOLUTE, ME), (&ABSOLUTE, ME)]);
    let attacker = |id, target, blocked| Attacker { blocked, ..Attacker::new(id, target, THEM, TypeSet::NONE) };
    let them = Target::Player(THEM);
    let attackers = vec![
        attacker(ids[1], them, true),
        attacker(ids[2], them, true),
        attacker(ids[3], them, true),
        attacker(ids[4], them, false),
        attacker(ids[5], Target::None, true),
    ];
    game.state.set_attackers(attackers.clone());
    game.state.update_turn(|t| t.set_step(Step::CombatDamage));
    let mut without = game.clone();
    let asked = deal_answering(&mut game, &[Answer::No, Answer::Yes]);
    let of: Vec<_> = asked.iter().map(|(_, kind)| match kind { RequestKind::May { source, .. } => *source, _ => ObjectId::NONE }).collect();
    assert_eq!(of, [ids[1], ids[2]]);
    assert_eq!(game.state.player(THEM).life, 16);
    let mut theirs = without.clone();
    theirs.state.update_obj(ids[0], |o| o.controller = THEM);
    deal_answering(&mut theirs, &[]);
    assert_eq!(theirs.state.player(THEM).life, 18);
    cantrip_api::Game::add_effect(&mut cx(&mut without), ids[0], ids[0], EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    deal_answering(&mut without, &[]);
    assert_eq!(without.state.player(THEM).life, 18);
}

/// CR 120.4a, 120.6: what is lethal to the creatures of the rule's controller is their power, at least 1, and to every other
/// creature its toughness; the source's ability gone, toughness again (CR 611.3a). Excess damage is measured the same way.
#[test]
fn lethal_damage_is_measured_by_power_only_for_the_rules_creatures() {
    for (power, lethal) in [(-2, 1), (0, 1), (2, 2), (6, 6)] {
        let (mut game, ids) = table(&[(&NEGATIVE, ME), (&NEGATIVE, THEM), (&LETHAL_BY_POWER, ME)]);
        let card = game.cards.id_of(&NEGATIVE);
        for &id in &ids[..2] {
            game.state.update_obj(id, |o| o.copy = Some(Copiable::of(card).sized(power, 4)));
        }
        let mut cx = cx(&mut game);
        let measured = |cx: &Cx, id| static_rules::lethal_damage_to(cx, id, &cx.chars(id));
        assert_eq!(measured(&cx, ids[0]), lethal, "power {power}");
        assert_eq!(measured(&cx, ids[1]), 4, "an opponent's creature");
        let excess = cantrip_api::Game::damage_result(&mut cx, ids[1], Target::Object(ids[0]), 7).excess();
        assert_eq!(excess, 7 - lethal as u32, "power {power}");
        cantrip_api::Game::add_effect(&mut cx, ids[2], ids[2], EffectKind::LoseAllAbilities, Duration::EndOfTurn);
        assert_eq!(measured(&cx, ids[0]), 4, "the rule's source lost its abilities");
    }
}

/// CR 704.5g, 704.5f: the state-based actions destroy by that measure, and a creature with 0 toughness dies by its toughness.
#[test]
fn the_state_based_actions_ask_what_is_lethal() {
    let (mut game, ids) = table(&[(&NEGATIVE, ME), (&NEGATIVE, ME), (&NEGATIVE, ME), (&NEGATIVE, ME), (&LETHAL_BY_POWER, ME)]);
    let card = game.cards.id_of(&NEGATIVE);
    for (&id, (power, toughness, damage)) in ids.iter().zip([(6, 2, 5), (0, 4, 1), (0, 4, 0), (3, 0, 0)]) {
        game.state.update_obj(id, |o| {
            o.copy = Some(Copiable::of(card).sized(power, toughness));
            o.damage = damage;
        });
    }
    crate::settle::state_based_actions_alone(&mut cx(&mut game)).expect("no choices");
    let there: Vec<bool> = ids[..4].iter().map(|&id| game.state.battlefield().contains(&id)).collect();
    assert_eq!(there, [true, false, true, false]);
}

/// `ME`'s `attacker` attacks `THEM`'s permanent `ids[1]`, a planeswalker or a battle with 2 loyalty or defense, blocked by
/// `ids[2..]`.
fn attack_a_permanent(attacker: &'static CardDef, attacked: &'static CardDef, blocker: Option<(i32, i32)>, loyalty: i32) -> (Game, Vec<ObjectId>) {
    let mut cards = vec![(attacker, ME), (attacked, THEM)];
    cards.extend(blocker.map(|_| (&NEGATIVE, THEM)));
    let (mut game, ids) = table(&cards);
    let kind = if attacked.is(CardType::Battle) { CounterKind::Defense } else { CounterKind::Loyalty };
    crate::counters::put(&mut cx(&mut game), ids[1], kind, loyalty, THEM, crate::counters::How::Effect);
    let attacked_chars = cx(&mut game).chars(ids[1]);
    game.state.set_attackers(vec![Attacker { blocked: blocker.is_some(), ..Attacker::new(ids[0], Target::Object(ids[1]), THEM, crate::ops::attackable_types(&attacked_chars)) }]);
    if let Some((power, toughness)) = blocker {
        let card = game.cards.id_of(&NEGATIVE);
        game.state.update_obj(ids[2], |o| o.copy = Some(Copiable::of(card).sized(power, toughness)));
        game.state.set_blocks(vec![Block { blocker: ids[2], attacker: ids[0], first_strike: false }]);
    }
    game.state.update_turn(|t| t.set_step(Step::CombatDamage));
    (game, ids)
}

/// Whether a request asks how much is past the planeswalker, and the most it takes.
fn most_past(kind: &RequestKind) -> Option<u32> {
    match kind {
        RequestKind::ChooseNumber { most, .. } => Some(*most),
        _ => None,
    }
}

/// CR 702.19c: damage past the planeswalker's loyalty goes to its controller as far as the attacker's controller chooses; with
/// trample alone, or with no damage past it, nothing is asked and all of it is the planeswalker's.
#[test]
fn trample_over_planeswalkers_assigns_what_is_past_the_loyalty_to_the_controller() {
    for (chosen, life, left) in [(5, 15, 0), (3, 17, 0), (0, 20, 0)] {
        let (mut game, ids) = attack_a_permanent(&PAST, &WALKER, None, 2);
        let asked = deal_answering(&mut game, &[Answer::Announce(chosen)]);
        assert_eq!(asked.iter().map(|(player, kind)| (*player, most_past(kind))).collect::<Vec<_>>(), [(ME, Some(5))]);
        assert_eq!(game.state.player(THEM).life, life);
        assert_eq!(game.state.obj(ids[1]).counters(CounterKind::Loyalty).max(0), left);
    }
    for (attacker, loyalty) in [(&TRAMPLER, 2), (&PAST, 7)] {
        let (mut game, _) = attack_a_permanent(attacker, &WALKER, None, loyalty);
        assert!(deal_answering(&mut game, &[]).is_empty());
        assert_eq!(game.state.player(THEM).life, 20);
    }
}

/// CR 702.19c: lethal damage to its blockers comes first - 3 to a 3/3, 2 to the planeswalker and 2 past it.
#[test]
fn trample_over_planeswalkers_counts_the_blockers_first() {
    let (mut game, ids) = attack_a_permanent(&PAST, &WALKER, Some((3, 3)), 2);
    let shares = Answer::Shares(vec![(ids[0], Some(ids[2]), 3), (ids[0], None, 4)]);
    let asked = deal_answering(&mut game, &[shares, Answer::Announce(2)]);
    assert_eq!(asked.last().and_then(|(_, kind)| most_past(kind)), Some(2));
    assert_eq!(game.state.player(THEM).life, 18);
    assert_eq!(game.state.obj(ids[2]).damage, 3);
    assert_eq!(game.state.obj(ids[1]).counters(CounterKind::Loyalty), 0);
}

/// CR 702.19c: what other creatures assign the planeswalker in the same step counts: 7 loyalty, 2 from another attacker, so 5 of
/// the 7 are needed.
#[test]
fn trample_over_planeswalkers_counts_other_attackers_damage() {
    let (mut game, ids) = attack_a_permanent(&PAST, &WALKER, Some((2, 2)), 7);
    let other = ids[2];
    game.state.set_blocks(Vec::new());
    game.state.update_obj(other, |o| o.controller = ME);
    let to = |id| Attacker::new(id, Target::Object(ids[1]), THEM, TypeSet::of(&[CardType::Planeswalker]));
    game.state.set_attackers(vec![to(ids[0]), to(other)]);
    let asked = deal_answering(&mut game, &[Answer::Announce(2)]);
    assert_eq!(asked.iter().map(|(_, kind)| most_past(kind)).collect::<Vec<_>>(), [Some(2)]);
    assert_eq!(game.state.player(THEM).life, 18);
    assert_eq!(game.state.obj(ids[1]).counters(CounterKind::Loyalty), 0);
}

/// CR 510.1, 101.4: the active player announces all of their attackers' damage, what goes past a planeswalker included, before the
/// defending player divides a blocker's among the creatures it blocks.
#[test]
fn what_goes_past_a_planeswalker_is_announced_before_the_defending_player_divides() {
    let (mut game, ids) = table(&[(&PAST, ME), (&WALKER, THEM), (&NEGATIVE, ME), (&NEGATIVE, ME), (&NEGATIVE, THEM)]);
    crate::counters::put(&mut cx(&mut game), ids[1], CounterKind::Loyalty, 2, THEM, crate::counters::How::Effect);
    let card = game.cards.id_of(&NEGATIVE);
    for &id in &ids[2..] {
        game.state.update_obj(id, |o| o.copy = Some(Copiable::of(card).sized(2, 4)));
    }
    let at_them = |id| Attacker { blocked: true, ..Attacker::new(id, Target::Player(THEM), THEM, TypeSet::NONE) };
    let at_it = Attacker::new(ids[0], Target::Object(ids[1]), THEM, WALKER.types);
    game.state.set_attackers(vec![at_it, at_them(ids[2]), at_them(ids[3])]);
    game.state.set_blocks(ids[2..4].iter().map(|&attacker| Block { blocker: ids[4], attacker, first_strike: false }).collect());
    game.state.update_turn(|t| t.set_step(Step::CombatDamage));
    let shares = Answer::Shares(vec![(ids[4], Some(ids[2]), 1), (ids[4], Some(ids[3]), 1)]);
    let asked = deal_answering(&mut game, &[Answer::Announce(5), shares]);
    assert_eq!(asked.iter().map(|(player, kind)| (*player, most_past(kind))).collect::<Vec<_>>(), [(ME, Some(5)), (THEM, None)]);
    assert_eq!(game.state.player(THEM).life, 15);
    assert_eq!([ids[2], ids[3], ids[4]].map(|id| game.state.obj(id).damage), [1, 1, 4]);
}

/// CR 702.19c: a planeswalker that is a creature blocks its own attacker with another creature: nothing goes past it while that
/// other blocker is not assigned lethal damage.
#[test]
fn trample_over_planeswalkers_goes_past_a_blocking_planeswalker_only_with_every_blocker_dealt_lethal() {
    for (to_other, most) in [(0, None), (3, Some(2))] {
        let (mut game, ids) = attack_a_permanent(&PAST, &WALKING_CREATURE, Some((3, 3)), 2);
        let blocks = [ids[1], ids[2]].map(|blocker| Block { blocker, attacker: ids[0], first_strike: false });
        game.state.set_blocks(blocks.to_vec());
        let mut shares = vec![(ids[0], Some(ids[1]), 7 - to_other), (ids[0], Some(ids[2]), to_other)];
        shares.retain(|share| share.2 > 0);
        let shares = Answer::Shares(shares);
        let mut answers = vec![shares];
        answers.extend(most.map(Answer::Announce));
        let asked = deal_answering(&mut game, &answers);
        assert_eq!(asked[1..].iter().map(|(_, kind)| most_past(kind)).collect::<Vec<_>>(), most.map(Some).into_iter().collect::<Vec<_>>());
        assert_eq!(game.state.player(THEM).life, 20 - most.unwrap_or(0) as i32);
    }
}

/// CR 702.19e: the planeswalker gone from combat, all of the damage is its controller's to be dealt, and nothing is asked - with
/// trample over planeswalkers alone: another creature then deals none (CR 506.4c), as does this one where a battle is gone.
#[test]
fn trample_over_planeswalkers_reaches_the_player_once_the_planeswalker_is_gone() {
    for (attacker, attacked, life) in [(&PAST, &WALKER, 13), (&TRAMPLER, &WALKER, 20), (&PAST, &BATTLE, 20)] {
        let (mut game, ids) = attack_a_permanent(attacker, attacked, None, 2);
        crate::ops::move_together(&mut cx(&mut game), &[crate::ops::Moving::to(ids[1], Zone::graveyard(THEM))], ZoneReason::Other);
        assert!(deal_answering(&mut game, &[]).is_empty());
        assert_eq!(game.state.player(THEM).life, life);
    }
}
