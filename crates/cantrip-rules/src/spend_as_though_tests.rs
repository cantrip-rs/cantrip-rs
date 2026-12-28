//! "You may spend white mana as though it were red mana" (CR 609.4b, `CardDef::spend_as_though`) over test cards: what the
//! advice of what can be cast reads (`Available::as_though`), which one type of mana stood for another reaches only its own
//! controller, and two such rules where one satisfies the other (CR 609.4a). Sunglasses of Urza's scenarios hold the
//! payments themselves, unit by unit.

use crate::actions::payable_options;
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEY: PlayerId = PlayerId(1);

/// A spell of {R}.
static RED: CardDef = CardDef {
    name: "As Though Test Shock",
    types: TypeSet::of(&[CardType::Sorcery]),
    cost: ManaCost { symbols: [0, 0, 0, 1, 0, 0], ..ManaCost::ZERO },
    ..CardDef::BLANK
};
/// A spell of {W}{R}.
static WHITE_RED: CardDef = CardDef {
    name: "As Though Test Lightning Helix",
    types: TypeSet::of(&[CardType::Sorcery]),
    cost: ManaCost { symbols: [1, 0, 0, 1, 0, 0], ..ManaCost::ZERO },
    ..CardDef::BLANK
};
/// A spell of {G}.
static GREEN: CardDef = CardDef {
    name: "As Though Test Giant Growth",
    types: TypeSet::of(&[CardType::Sorcery]),
    cost: ManaCost { symbols: [0, 0, 0, 0, 1, 0], ..ManaCost::ZERO },
    ..CardDef::BLANK
};

/// "You may spend white mana as though it were red mana."
fn white_as_red(_: &dyn Query, asker: &Asker, spending: &SpendingAsked, mana: Mana, other: Mana) -> bool {
    spending.player == asker.controller && mana == Mana::W && other == Mana::R
}
static SUNGLASSES: CardDef = CardDef { name: "As Though Test Sunglasses", types: TypeSet::of(&[CardType::Artifact]), spend_as_though: &[white_as_red], ..CardDef::BLANK };

/// "You may spend red mana as though it were green mana."
fn red_as_green(_: &dyn Query, asker: &Asker, spending: &SpendingAsked, mana: Mana, other: Mana) -> bool {
    spending.player == asker.controller && mana == Mana::R && other == Mana::G
}
static GOGGLES: CardDef = CardDef { name: "As Though Test Goggles", types: TypeSet::of(&[CardType::Artifact]), spend_as_though: &[red_as_green], ..CardDef::BLANK };

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// Whether `spell` is offered to you from your hand with `pool` in your pool, the permanents `yours` yours and `theirs`
/// the other player's.
fn offered(spell: &'static CardDef, yours: &[&'static CardDef], theirs: &[&'static CardDef], pool: [u32; 6]) -> bool {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&RED, &WHITE_RED, &GREEN, &SUNGLASSES, &GOGGLES])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let card = game.state.push_obj(Obj::new(table.id_of(spell), YOU, Zone::hand(YOU)));
    game.state.zone_push(Zone::hand(YOU), card);
    for (player, defs) in [(YOU, yours), (THEY, theirs)] {
        for def in defs {
            let id = game.state.push_obj(Obj::new(table.id_of(def), player, Zone::BATTLEFIELD));
            game.state.zone_push(Zone::BATTLEFIELD, id);
        }
    }
    game.state.update_player(YOU, |p| p.pool = ManaPool(pool));
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    payable_options(&mut cx(&mut game), YOU).iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(card))
}

const W: [u32; 6] = [1, 0, 0, 0, 0, 0];
const U: [u32; 6] = [0, 1, 0, 0, 0, 0];
const WW: [u32; 6] = [2, 0, 0, 0, 0, 0];

/// CR 609.4b: white mana pays {R} for the rule's controller only, and only white mana - blue pays nothing it would not.
#[test]
fn white_mana_spent_as_though_it_were_red_pays_a_red_symbol_for_its_controller() {
    assert!(!offered(&RED, &[], &[], W), "white mana paid {{R}} with no rule");
    assert!(offered(&RED, &[&SUNGLASSES], &[], W), "white mana did not pay {{R}} as though it were red");
    assert!(!offered(&RED, &[&SUNGLASSES], &[], U), "blue mana paid {{R}}");
    assert!(!offered(&RED, &[], &[&SUNGLASSES], W), "an opponent's rule let you spend white as red");
}

/// CR 609.4b: one unit pays one symbol - a single white mana can't pay both {W} and {R}; two can.
#[test]
fn one_white_mana_does_not_pay_both_a_white_and_a_red_symbol() {
    assert!(!offered(&WHITE_RED, &[&SUNGLASSES], &[], W), "one white mana paid {{W}}{{R}}");
    assert!(offered(&WHITE_RED, &[&SUNGLASSES], &[], WW), "two white mana did not pay {{W}}{{R}}");
}

/// CR 609.4a: white as though red, and red as though green, let white be spent as though it were green; neither alone does.
#[test]
fn a_rule_that_satisfies_another_applies_with_it() {
    assert!(!offered(&GREEN, &[&SUNGLASSES], &[], W), "white paid {{G}} as though red alone");
    assert!(!offered(&GREEN, &[&GOGGLES], &[], W), "white paid {{G}} as though red with only red as green");
    assert!(offered(&GREEN, &[&SUNGLASSES, &GOGGLES], &[], W), "white as red as green did not pay {{G}}");
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}
/// "{B}: Nothing."
static HORROR: CardDef = CardDef { name: "As Though Test Horror", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), abilities: &[ability(cost("{B}"), nothing, "{B}: Nothing.")], ..CardDef::BLANK };
/// "{R}{G}: Nothing."
static DEVICE: CardDef = CardDef { name: "As Though Test Device", types: TypeSet::of(&[CardType::Artifact]), abilities: &[ability(cost("{R}{G}"), nothing, "{R}{G}: Nothing.")], ..CardDef::BLANK };

/// Whether your Horror's ability number `index` looks payable from `pool`, once an effect of a permanent of `giver`'s gave it the
/// abilities of the other player's Device, blue mana to be spent on them as though of any color where `blue`.
fn given_looks(giver: PlayerId, blue: bool, pool: [u32; 6], index: u8) -> bool {
    use cantrip_api::Game as _;
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&HORROR, &DEVICE, &GOGGLES])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let mut put = |def: &'static CardDef, player: PlayerId| {
        let id = game.state.push_obj(Obj::new(table.id_of(def), player, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let (horror, device, source) = (put(&HORROR, YOU), put(&DEVICE, THEY), put(&GOGGLES, giver));
    cx(&mut game).gains_activated_abilities_of(source, horror, device, blue.then_some(Mana::U), Duration::EndOfTurn);
    game.state.update_player(YOU, |p| p.pool = ManaPool(pool));
    game.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    payable_options(&mut cx(&mut game), YOU).iter().any(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(horror) && o.index == index)
}

/// "You may spend blue mana as though it were mana of any color to activate those abilities" (CR 609.4b): the abilities the effect
/// gave, not the creature's own, blue mana alone, and for the effect's controller alone.
#[test]
fn blue_mana_pays_any_color_of_the_abilities_an_effect_gave_and_no_other() {
    let (uu, u, ww) = ([0, 2, 0, 0, 0, 0], U, WW);
    assert!(given_looks(YOU, true, uu, 1), "two blue mana did not pay the given {{R}}{{G}}");
    assert!(!given_looks(YOU, true, u, 1), "one blue mana paid both symbols");
    assert!(!given_looks(YOU, true, uu, 0), "blue mana paid the creature's own {{B}}");
    assert!(!given_looks(YOU, true, ww, 1), "white mana paid as though blue");
    assert!(!given_looks(YOU, false, uu, 1), "blue mana paid with no such permission");
    assert!(!given_looks(THEY, true, uu, 1), "another player's effect let you spend blue so");
}

/// "Those abilities" are the ones the effect gives: one the creature used, lost to an effect and has again (CR 607.5: another, for what is
/// linked to it) is given by the same effect still, so blue mana pays for it as before.
#[test]
fn blue_mana_pays_for_a_given_ability_used_lost_and_had_again() {
    use cantrip_api::Game as _;
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&HORROR, &DEVICE])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let mut put = |def: &'static CardDef, player: PlayerId| {
        let id = game.state.push_obj(Obj::new(table.id_of(def), player, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let (horror, device) = (put(&HORROR, YOU), put(&DEVICE, THEY));
    let mut cx = cx(&mut game);
    cx.gains_activated_abilities_of(horror, horror, device, Some(Mana::U), Duration::Indefinite);
    let given = |cx: &Cx| {
        let chars = cx.chars(horror);
        let ability = chars.abilities().nth(1).expect("the given ability");
        AbilityInstance { ability, acquisition: crate::activate::instance_nth(cx, horror, &chars, 1) }
    };
    let blue = |cx: &Cx| crate::static_rules::activating_as_though(cx, YOU, horror, given(cx))[Mana::U as usize];
    let first = given(&cx);
    assert_eq!(blue(&cx), 0b1_1101);
    let text = cx.cards().linked_card(first.ability.card);
    crate::given::used(&mut cx, horror, text, first.acquisition.acquired);
    cx.add_effect(device, horror, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    assert_eq!(cx.chars(horror).abilities().count(), 0);
    cx.g.state.effects_retain(|e| e.kind != EffectKind::LoseAllAbilities);
    crate::ops::settle_lasting_and_control(&mut cx);
    assert_ne!(given(&cx).acquisition, first.acquisition, "another, for a limit or a link");
    assert_eq!(blue(&cx), 0b1_1101);
}

/// "You may spend blue mana as though it were mana of any color to pay the activation costs of this creature's abilities."
fn blue_for_its_own(_: &dyn Query, asker: &Asker, spending: &SpendingAsked, mana: Mana, other: Mana) -> bool {
    spending.player == asker.controller && spending.source == Some(asker.source) && matches!(spending.purpose, SpendingFor::Activating(..)) && mana == Mana::U && other.color().is_some()
}
/// "{R}{G}: Nothing", and the permission above for it.
static ELEMENTAL: CardDef = CardDef { name: "As Though Test Elemental", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), spend_as_though: &[blue_for_its_own], ..DEVICE };

/// CR 609.4b: a permanent's rule for the activation costs of its own abilities reaches those alone - not another permanent's, nor a
/// spell -, for its controller, with blue mana.
#[test]
fn a_rule_for_a_permanents_own_abilities_reaches_no_other_payment() {
    let looks = |player: PlayerId, pool: [u32; 6]| {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&ELEMENTAL, &DEVICE, &RED])));
        let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        let [elemental, device, spell] = [(&ELEMENTAL, player, Zone::BATTLEFIELD), (&DEVICE, YOU, Zone::BATTLEFIELD), (&RED, YOU, Zone::hand(YOU))].map(|(def, player, zone)| {
            let id = game.state.push_obj(Obj::new(table.id_of(def), player, zone));
            game.state.zone_push(zone, id);
            id
        });
        game.state.update_player(YOU, |p| p.pool = ManaPool(pool));
        game.state.update_turn(|t| {
            t.active = YOU;
            t.priority = YOU;
            t.set_step(Step::PrecombatMain);
        });
        let options = payable_options(&mut cx(&mut game), YOU);
        [elemental, device, spell].map(|id| options.iter().any(|o| o.source == Some(id)))
    };
    assert_eq!(looks(YOU, [0, 2, 0, 0, 0, 0]), [true, false, false], "two blue mana pay its own {{R}}{{G}} alone");
    assert_eq!(looks(YOU, U), [false, false, false], "one unit pays one symbol");
    assert_eq!(looks(YOU, WW), [false, false, false], "white mana is no blue");
    assert_eq!(looks(THEY, [0, 2, 0, 0, 0, 0]), [false, false, false]);
}
