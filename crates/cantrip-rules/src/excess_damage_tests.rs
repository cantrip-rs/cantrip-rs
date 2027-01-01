//! Excess actually dealt (CR 120.10): Violent Echoes, Toralf and Aegar share this rules information.
use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;
const YOU: PlayerId = PlayerId(0);
static BEAR: CardDef =
    CardDef { name: "Excess Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(4), ..CardDef::BLANK };
static TOUCH: CardDef = CardDef { name: "Excess Touch", keywords: Keywords::of(&[Keyword::Deathtouch]), ..BEAR };
static INFECT: CardDef = CardDef { name: "Excess Infect", keywords: Keywords::of(&[Keyword::Infect]), ..BEAR };
static WALKER: CardDef = CardDef { name: "Excess Walker", types: TypeSet::of(&[CardType::Planeswalker]), ..CardDef::BLANK };
static BATTLE: CardDef = CardDef { name: "Excess Battle", types: TypeSet::of(&[CardType::Battle]), ..CardDef::BLANK };
static MULTI: CardDef =
    CardDef { name: "Excess Multitype", types: TypeSet::of(&[CardType::Creature, CardType::Planeswalker, CardType::Battle]), ..BEAR };
fn to_self(_: &dyn Query, a: &Asker, d: &DamageEvent) -> bool {
    d.target == Target::Object(a.source)
}
fn two(_: &dyn Query, _: &Asker, _: &DamageEvent) -> u32 {
    2
}
static SHIELDED: CardDef =
    CardDef { name: "Excess Shielded", preventions: &[PreventionDef { hint: "prevent two", applies: to_self, amount: PreventionAmount::Specific(two), then: None }], ..BEAR };
static IMMUNE: CardDef =
    CardDef { name: "Excess Immune", preventions: &[PreventionDef { hint: "prevent all", applies: to_self, amount: PreventionAmount::All, then: None }], ..BEAR };
fn to_another(_: &dyn Query, a: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Damage(d) if matches!(d.target, Target::Object(id) if id != a.source))
}
fn redirect(_: &dyn Query, a: &Asker, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.target = Target::Object(a.source);
    }
}
static REDIRECTOR: CardDef = CardDef {
    name: "Excess Redirector",
    replacements: &[replacement(ReplacementKind::Damage, to_another, redirect, "redirect to this")],
    ..BEAR
};
/// Harm's Way's shape: 2 of the damage is dealt to a planeswalker instead.
fn all_but_two(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.amount -= 2;
    }
}
fn two_to_this(_: &dyn Query, a: &Asker, _: &DamageEvent, _: &DamageEvent) -> Vec<DamageComponent> {
    vec![DamageComponent::Redirected { target: Target::Object(a.source), amount: 2 }]
}
static PART_TAKER: CardDef = CardDef {
    name: "Excess Part Taker",
    replacements: &[replacement(ReplacementKind::Damage, to_another, all_but_two, "two of it to this").with_damage(two_to_this)],
    ..WALKER
};
/// Two more damage to the same permanent at the same time, from this: Eye for an Eye's damage, moved by a second redirection.
fn unchanged(_: &dyn Query, _: &Asker, _: &mut Proposal) {}
fn two_from_this(_: &dyn Query, a: &Asker, before: &DamageEvent, _: &DamageEvent) -> Vec<DamageComponent> {
    vec![DamageComponent::Additional(DamageEvent { source: a.source, amount: 2, ..*before })]
}
static ADDER: CardDef = CardDef {
    name: "Excess Adder",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Damage, to_another, unchanged, "two from this too").with_damage(two_from_this)],
    ..CardDef::BLANK
};
static TOUCH_ADDER: CardDef = CardDef { name: "Excess Touch Adder", keywords: Keywords::of(&[Keyword::Deathtouch]), ..ADDER };
fn to_self_proposed(_: &dyn Query, a: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Damage(d) if d.target == Target::Object(a.source))
}
fn heal(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.heal_marked = true;
    }
}
/// Wolverine, Fierce Fighter's "instead that damage is dealt, but all other damage already dealt to him is healed".
static HEALER: CardDef = CardDef {
    name: "Excess Healer",
    replacements: &[replacement(ReplacementKind::Damage, to_self_proposed, heal, "heal the rest")],
    ..BEAR
};
fn damage(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Damage(_))
}
fn double(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.amount *= 2;
    }
}
static DOUBLER: CardDef = CardDef {
    name: "Excess Doubler",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Damage, damage, double, "double")],
    ..CardDef::BLANK
};
fn ascendant_itself(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected
}
fn ascendant_toughness(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if q.state().player(q.state().obj(source).controller).life >= 30 {
        chars.power = Some(chars.power.unwrap_or(0) + 5);
        chars.toughness = Some(chars.toughness.unwrap_or(0) + 5);
    }
}
static ASCENDANT: CardDef = CardDef {
    name: "Excess Serra Ascendant",
    power: Some(1),
    toughness: Some(1),
    statics: &[static_ability(
        Layer::PtModify,
        ascendant_itself,
        ascendant_toughness,
        "As long as you have 30 or more life, this creature gets +5/+5.",
    )],
    ..BEAR
};
static REDIRECTING_ASCENDANT: CardDef = CardDef {
    name: "Excess Redirecting Ascendant",
    replacements: &[replacement(ReplacementKind::Damage, to_another, redirect, "redirect to this")],
    ..ASCENDANT
};
static EXCESS_WATCHER: CardDef = CardDef {
    name: "Excess Watcher",
    abilities: &[triggered(when_dealt_excess_damage(|_, _, _| true), |_, _| Ok(()), "Whenever a permanent is dealt excess damage, do nothing.")],
    ..BEAR
};
static EXCESS_AMOUNT_WATCHER: CardDef = CardDef {
    name: "Excess Amount Watcher",
    abilities: &[triggered(when_dealt_excess_damage(|_, _, _| true), |_, _| Ok(()), "Whenever a permanent is dealt excess damage, do nothing.").damage_amount()],
    ..BEAR
};
fn game(defs: &[&'static CardDef]) -> (Game, Vec<ObjectId>) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([
        &BEAR,
        &TOUCH,
        &INFECT,
        &WALKER,
        &BATTLE,
        &MULTI,
        &SHIELDED,
        &IMMUNE,
        &REDIRECTOR,
        &PART_TAKER,
        &ADDER,
        &TOUCH_ADDER,
        &DOUBLER,
        &ASCENDANT,
        &REDIRECTING_ASCENDANT,
        &HEALER,
        &EXCESS_WATCHER,
        &EXCESS_AMOUNT_WATCHER,
    ])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    g.state.update_turn(|t| t.number = 1);
    let mut ids = Vec::new();
    for &def in defs {
        let id = g.state.push_obj(Obj::new(table.id_of(def), YOU, Zone::BATTLEFIELD));
        let timestamp = g.state.timestamp();
        g.state.update_obj(id, |o| o.timestamp = timestamp);
        g.state.zone_push(Zone::BATTLEFIELD, id);
        g.state.see_statics();
        ids.push(id);
    }
    (g, ids)
}
fn cx(g: &mut Game) -> Cx<'_> {
    Cx {
        g,
        frame: usize::MAX,
        cursor: 0,
        mana_source: None,
        entering: None,
        lineage: Vec::new(), damage: None,
        asked_at: None,
        doer: None,
        producing: None, reached: None,
    }
}
fn hit(g: &mut Game, source: ObjectId, target: ObjectId, amount: u32) -> DamageResult {
    cantrip_api::Game::damage_result(&mut cx(g), source, Target::Object(target), amount)
}
fn to(target: Target, amount: u32, excess: u32) -> DamageTo {
    DamageTo { target, amount, excess, creature: matches!(target, Target::Object(_)) }
}
fn recorded(g: &Game) -> Vec<(Target, u32, u32)> {
    g.log
        .iter()
        .filter_map(|r| match r.event {
            Event::Damage { target, amount, recipient_excess, .. } => Some((target, amount, recipient_excess)),
            _ => None,
        })
        .collect()
}
#[test]
fn excess_damage_uses_toughness_and_preexisting_marks_and_exact_lethal() {
    for (marks, amount, excess) in [(0, 4, 0), (0, 6, 2), (2, 6, 4), (4, 1, 1)] {
        let (mut g, ids) = game(&[&BEAR, &BEAR]);
        g.state.update_obj(ids[1], |o| o.damage = marks);
        assert_eq!(hit(&mut g, ids[0], ids[1], amount), DamageResult { dealt: vec![to(Target::Object(ids[1]), amount, excess)] });
        assert_eq!(recorded(&g), [(Target::Object(ids[1]), amount, excess)]);
    }
}
#[test]
fn excess_damage_uses_loyalty_defense_and_greatest_of_multiple_types() {
    for (def, loyalty, defense, excess) in [(&WALKER, 3, 0, 3), (&BATTLE, 0, 5, 1), (&MULTI, 2, 1, 5)] {
        let (mut g, ids) = game(&[&BEAR, def]);
        crate::counters::put(&mut cx(&mut g), ids[1], CounterKind::Loyalty, loyalty, YOU, crate::counters::How::Effect);
        crate::counters::put(&mut cx(&mut g), ids[1], CounterKind::Defense, defense, YOU, crate::counters::How::Effect);
        assert_eq!(hit(&mut g, ids[0], ids[1], 6).excess(), excess);
    }
}
#[test]
fn excess_damage_is_based_on_actual_prevented_and_replaced_amounts() {
    let (mut g, ids) = game(&[&BEAR, &SHIELDED]);
    assert_eq!(hit(&mut g, ids[0], ids[1], 7), DamageResult { dealt: vec![to(Target::Object(ids[1]), 5, 1)] });
    let (mut g, ids) = game(&[&BEAR, &IMMUNE]);
    assert_eq!(hit(&mut g, ids[0], ids[1], 7), DamageResult::default());
    assert!(recorded(&g).is_empty());
    let (mut g, ids) = game(&[&BEAR, &BEAR, &DOUBLER]);
    assert_eq!(hit(&mut g, ids[0], ids[1], 3), DamageResult { dealt: vec![to(Target::Object(ids[1]), 6, 2)] });
}
#[test]
fn excess_damage_names_the_redirected_recipient_and_players_have_none() {
    let (mut g, ids) = game(&[&BEAR, &BEAR, &REDIRECTOR]);
    assert_eq!(hit(&mut g, ids[0], ids[1], 6), DamageResult { dealt: vec![to(Target::Object(ids[2]), 6, 2)] });
    assert_eq!(g.state.obj(ids[1]).damage, 0);
    let (mut g, ids) = game(&[&BEAR]);
    assert_eq!(
        cantrip_api::Game::damage_result(&mut cx(&mut g), ids[0], Target::Player(PlayerId(1)), 6),
        DamageResult { dealt: vec![to(Target::Player(PlayerId(1)), 6, 0)] }
    );
}
/// A redirection of a part (CR 614.9) leaves two recipients, each with an excess of its own (CR 120.10): all of it, one's own or a
/// creature's is what a card's words ask for.
#[test]
fn excess_damage_of_a_part_dealt_elsewhere_is_each_recipients_own() {
    for (amount, on_bear) in [(7, 1), (6, 0)] {
        let (mut g, ids) = game(&[&BEAR, &BEAR, &PART_TAKER]);
        crate::counters::put(&mut cx(&mut g), ids[2], CounterKind::Loyalty, 1, YOU, crate::counters::How::Effect);
        let result = hit(&mut g, ids[0], ids[1], amount);
        assert_eq!(result.excess(), on_bear + 1);
        assert_eq!(result.excess_to(Target::Object(ids[1])), on_bear);
        assert_eq!(result.excess_to(Target::Object(ids[2])), 1);
        assert_eq!(result.excess_to_a_creature(), on_bear > 0, "a planeswalker's excess is no creature's");
    }
}
/// What another source dealt at the same time counts toward lethal damage first, and only what the instruction's own source dealt
/// above the rest of it is dealt this way (CR 120.4a): from deathtouch, all but 1 of it where the other left something to deal.
#[test]
fn excess_damage_beside_another_sources_is_what_its_own_source_dealt_above_lethal() {
    for (source, adder, amount, excess) in
        [(&BEAR, &ADDER, 4, 2), (&TOUCH, &ADDER, 4, 3), (&TOUCH, &ADDER, 1, 0), (&BEAR, &TOUCH_ADDER, 4, 4), (&TOUCH, &TOUCH_ADDER, 4, 4)]
    {
        let (mut g, ids) = game(&[source, &BEAR, adder]);
        let result = hit(&mut g, ids[0], ids[1], amount);
        assert_eq!(result, DamageResult { dealt: vec![to(Target::Object(ids[1]), amount, excess)] }, "{} beside {}", source.name, adder.name);
    }
}
/// CR 120.4a: damage beyond 1 from a source with deathtouch is excess, noncombat damage as much as combat.
#[test]
fn excess_damage_noncombat_deathtouch_counts_one_as_lethal() {
    let (mut g, ids) = game(&[&TOUCH, &BEAR]);
    assert_eq!(hit(&mut g, ids[0], ids[1], 6).excess(), 5);
}
/// A creature already marked with lethal damage takes no further damage as lethal, deathtouch or not (CR 120.4a, 120.6).
#[test]
fn excess_damage_deathtouch_to_a_creature_already_marked_lethal_is_all_excess() {
    let (mut g, ids) = game(&[&TOUCH, &BEAR]);
    g.state.update_obj(ids[1], |o| o.damage = 4);
    assert_eq!(hit(&mut g, ids[0], ids[1], 6).excess(), 6);
}
#[test]
fn excess_damage_sums_a_simultaneous_event_and_preserves_predamage_loyalty() {
    for (def, excess) in [(&BEAR, 3), (&WALKER, 4)] {
        let (mut g, ids) = game(&[&BEAR, &BEAR, def]);
        crate::counters::put(&mut cx(&mut g), ids[2], CounterKind::Loyalty, 3, YOU, crate::counters::How::Effect);
        assert_eq!(
            ops::damage_together(&mut cx(&mut g), &[(ids[0], Target::Object(ids[2]), 3), (ids[1], Target::Object(ids[2]), 4)]),
            [3, 4]
        );
        assert_eq!(recorded(&g), [(Target::Object(ids[2]), 3, excess), (Target::Object(ids[2]), 4, excess)]);
    }
}
/// "Whenever [a permanent] is dealt excess damage" (CR 120.10, 603.2c): one trigger for each permanent dealt some at once, with its
/// whole excess counted once, though the record of each of its sources has it; none for exactly lethal damage.
#[test]
fn an_excess_damage_trigger_carries_each_recipients_excess_once() {
    let (mut g, ids) = game(&[&BEAR, &BEAR, &BEAR, &BEAR, &BEAR, &EXCESS_WATCHER, &EXCESS_AMOUNT_WATCHER]);
    let (a, b) = (ids[0], ids[1]);
    let hits = [(a, ids[2], 3), (a, ids[3], 5), (b, ids[2], 4), (b, ids[4], 4)].map(|(from, to, n)| (from, Target::Object(to), n));
    ops::damage_together(&mut cx(&mut g), &hits);
    let carried = |watcher: ObjectId| -> Vec<_> {
        g.state.triggers.iter().filter(|t| t.source == watcher).map(|t| (t.subject, t.data[0], t.event_amount)).collect()
    };
    let both = [(Target::Object(ids[2]), 3), (Target::Object(ids[3]), 1)];
    assert_eq!(carried(ids[5]), both.map(|(to, n)| (to, n, None)));
    assert_eq!(carried(ids[6]), both.map(|(to, n)| (to, n, Some(n))));
}
/// All records of an event but its first say they are together with the one before (CR 120.2), so two sources' damage at once is told from
/// the same excess dealt by one and then by the other, whether or not another recipient's record stands between.
#[test]
fn damage_dealt_together_is_told_from_damage_dealt_right_after_it() {
    let (mut g, ids) = game(&[&BEAR, &BEAR, &BEAR]);
    let (a, b, hurt) = (ids[0], ids[1], ids[2]);
    ops::damage_together(&mut cx(&mut g), &[(a, Target::Object(hurt), 2), (a, Target::Player(YOU), 1), (b, Target::Object(hurt), 3)]);
    hit(&mut g, a, hurt, 1);
    hit(&mut g, b, hurt, 1);
    let dealt: Vec<_> = g.log.iter().filter_map(|r| DamageDealt::of(&r.event)).map(|d| (d.source, d.recipient_excess, d.together)).collect();
    assert_eq!(dealt, [(a, 1, false), (a, 0, true), (b, 1, true), (a, 1, false), (b, 1, false)]);
}
#[test]
fn excess_damage_uses_toughness_before_simultaneous_infect_counters() {
    let (mut g, ids) = game(&[&INFECT, &BEAR, &BEAR]);
    ops::damage_together(&mut cx(&mut g), &[(ids[0], Target::Object(ids[2]), 2), (ids[1], Target::Object(ids[2]), 4)]);
    assert_eq!(recorded(&g), [(Target::Object(ids[2]), 2, 2), (Target::Object(ids[2]), 4, 2)]);
}
#[test]
fn excess_damage_zero_or_a_missing_recipient_deals_nothing() {
    let (mut g, ids) = game(&[&BEAR, &BEAR]);
    assert_eq!(hit(&mut g, ids[0], ids[1], 0), DamageResult::default());
    g.state.zone_remove(Zone::BATTLEFIELD, ids[1]);
    g.state.update_obj(ids[1], |o| o.zone = Zone::graveyard(YOU));
    g.state.zone_push(Zone::graveyard(YOU), ids[1]);
    assert_eq!(hit(&mut g, ids[0], ids[1], 6), DamageResult::default());
}

/// CR 702.2c's one-damage lethal exception is for combat damage assigned.
#[test]
fn excess_damage_combat_deathtouch_counts_one_as_lethal() {
    let (mut g, ids) = game(&[&TOUCH, &BEAR]);
    assert_eq!(ops::damage_result(&mut cx(&mut g), ids[0], Target::Object(ids[1]), 6, true).excess(), 5);
}

/// Damage to an earlier recipient must not lower the pre-event toughness used by a later one (CR 120.10).
#[test]
fn excess_damage_snapshots_all_recipients_before_any_simultaneous_damage() {
    let (mut g, ids) = game(&[&BEAR, &ASCENDANT]);
    g.state.update_player(YOU, |p| p.life = 30);
    ops::damage_together(&mut cx(&mut g), &[(ids[0], Target::Player(YOU), 3), (ids[0], Target::Object(ids[1]), 3)]);
    assert_eq!(recorded(&g), [(Target::Player(YOU), 3, 0), (Target::Object(ids[1]), 3, 0)]);
}

#[test]
fn excess_damage_snapshots_redirected_recipients_before_the_simultaneous_event() {
    let (mut g, ids) = game(&[&BEAR, &BEAR, &REDIRECTING_ASCENDANT]);
    g.state.update_player(YOU, |p| p.life = 30);
    ops::damage_together(&mut cx(&mut g), &[(ids[0], Target::Player(YOU), 3), (ids[0], Target::Object(ids[1]), 3)]);
    assert_eq!(recorded(&g), [(Target::Player(YOU), 3, 0), (Target::Object(ids[2]), 3, 0)]);
}
#[test]
fn excess_damage_combat_snapshots_recipients_before_any_assignment() {
    let (mut g, ids) = game(&[&BEAR, &ASCENDANT]);
    g.state.update_player(YOU, |p| p.life = 30);
    let hits = [(ids[0], Target::Player(YOU), 3), (ids[0], Target::Object(ids[1]), 3)];
    let mut cx = cx(&mut g);
    let mut batch = ops::DamageBatch::new(&cx, &hits);
    let mut events: Vec<Event> =
        hits.into_iter().filter_map(|(s, t, n)| ops::deal_damage_with(&mut cx, s, t, n, true, &mut batch)).collect();
    batch.finish(&mut cx, &mut events);
    assert_eq!(recorded(&g), [(Target::Player(YOU), 3, 0), (Target::Object(ids[1]), 3, 0)]);
}

/// Damage healed as this damage is dealt (Wolverine, Fierce Fighter) is no longer marked: lethal is the whole toughness.
#[test]
fn excess_damage_heals_the_marks_its_replacement_heals() {
    let (mut g, ids) = game(&[&BEAR, &HEALER]);
    g.state.update_obj(ids[1], |o| o.damage = 2);
    assert_eq!(hit(&mut g, ids[0], ids[1], 6).excess(), 2);
    assert_eq!(g.state.obj(ids[1]).damage, 6);
}

/// Healing (CR 701.69a) removes marked damage and its deathtouch state.
#[test]
fn heal_removes_all_marked_damage() {
    let (mut g, ids) = game(&[&BEAR]);
    g.state.update_obj(ids[0], |o| {
        o.damage = 3;
        o.deathtouched = true;
    });
    let mut cx = cx(&mut g);
    cantrip_api::Game::heal(&mut cx, ids[0]);
    assert_eq!(g.state.obj(ids[0]).damage, 0);
    assert!(!g.state.obj(ids[0]).deathtouched);
}
