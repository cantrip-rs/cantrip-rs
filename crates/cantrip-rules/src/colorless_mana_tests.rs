//! Colorless mana and mana limited by {C}, over test cards: "you may spend colorless mana as though it were mana of any color to
//! cast that spell" (CR 609.4b, `PlayGrant::colorless_as_any_color`), and mana from snow sources so (`snow_as_any_color`), "spend this mana only to cast a colorless spell, activate an
//! ability of a colorless permanent, or pay a cost that contains {C}" (CR 106.6, `ManaRestriction::Colorless`); and a modal
//! triggered ability that chooses both modes when its spell was kicked (CR 603.3c, `ModalDef::when_paid`).

use crate::advice::{looks_payable, Advice};
use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEY: PlayerId = PlayerId(1);

fn gain_one(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    Ok(())
}

fn gain_ten(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 10);
    Ok(())
}

static LAND: CardDef = CardDef { name: "Colorless Mana Test Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static WHITE_RED: CardDef = CardDef {
    name: "Colorless Mana Test Helix",
    cost: mana("{W}{R}"),
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[], gain_one),
    ..CardDef::BLANK
};

/// Permanents whose mana ability gives two colorless mana, for {W} and for {1}, and one that turns a mana into a colorless one.
static WELL_FOR_WHITE: CardDef = CardDef {
    name: "Colorless Mana Test White Well",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(cost("{W}, {T}"), add_n(Mana::C, 2), "{W}, {T}: Add {C}{C}.")],
    ..CardDef::BLANK
};
static WELL_FOR_ANY: CardDef = CardDef {
    name: "Colorless Mana Test Well",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(cost("{1}, {T}"), add_n(Mana::C, 2), "{1}, {T}: Add {C}{C}.")],
    ..CardDef::BLANK
};
static BLEACHER: CardDef = CardDef {
    name: "Colorless Mana Test Bleacher",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(cost("{1}"), add(Mana::C), "{1}: Add {C}.")],
    ..CardDef::BLANK
};

/// A sorcery for {C}.
static VOID: CardDef = CardDef {
    name: "Colorless Mana Test Void",
    cost: mana("{C}"),
    ..WHITE_RED
};

fn two_more(_: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::more(2)
}
/// Whose effect lets a card be cast for {2} more.
static DEARER: CardDef = CardDef {
    name: "Colorless Mana Test Dearer",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    lasting_cost_changes: &[LastingCostChange { text: "", change: two_more, next: None }],
    ..CardDef::BLANK
};

fn cast_this(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source => Fired::PLAIN,
        _ => None,
    }
}

static CHOICE: ModalDef = modes(&[mode(gain_one, "You gain 1 life."), mode(gain_ten, "You gain 10 life.")]).when_paid(2, 2);
/// "Kicker {C}. When you cast this spell, choose one. If it was kicked, choose both instead."
static KICKED: CardDef = CardDef {
    name: "Colorless Mana Test Kicked",
    cost: mana("{1}"),
    has_cost: true,
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    kicker: kicker(mana("{C}")),
    abilities: &[modal_triggered(when_this_spell_is_cast(cast_this), &CHOICE, "When you cast this spell, choose one. If it was kicked, choose both instead.")],
    ..CardDef::BLANK
};

/// Your precombat main phase with priority, `card` in `zone`, and this mana in your pool.
fn game(card: &'static CardDef, zone: Zone, pool: [u32; 6]) -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&LAND, &WHITE_RED, &KICKED, &WELL_FOR_WHITE, &WELL_FOR_ANY, &BLEACHER, &VOID, &DEARER])));
    let deck = || vec![table.id_of(&LAND); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    for (mana, n) in Mana::ALL.into_iter().zip(pool).filter(|&(_, n)| n > 0) {
        g.state.add_mana(YOU, mana, n, ObjectId::NONE, None, ManaLasts::Step, false);
    }
    let id = g.state.push_obj(Obj::new(table.id_of(card), YOU, zone));
    g.state.zone_push(zone, id);
    g.state.see_statics();
    (g, id)
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// Casts `card`, kicked if `kicked`, from the pool; whether it could be, and the numbers of modes its trigger asked for.
fn cast(g: &mut Game, card: ObjectId, kicked: bool) -> (bool, Option<u8>) {
    let r = next(g);
    let RequestKind::Priority { options } = &r.kind else { panic!("priority first, got {:?}", r.kind) };
    let Some(o) = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)) else { return (false, None) };
    g.answer(r.id, r.player, Answer::Act(Action::of(o))).expect("the cast");
    let mut modes = None;
    loop {
        let r = next(g);
        let answer = match &r.kind {
            RequestKind::PayCosts { announcing: true, .. } => Answer::Announce(u32::from(kicked)),
            RequestKind::PayCosts { options, .. } => {
                let pay = [ActionKind::ConfirmCasting, ActionKind::AssignMana, ActionKind::CancelCasting]
                    .iter()
                    .find_map(|&kind| options.iter().find(|o| o.kind == kind))
                    .expect("the payment goes on or is given up");
                Answer::Act(Action::of(pay))
            }
            RequestKind::ChooseModes { count, .. } => {
                modes = Some(*count);
                Answer::Modes(vec![0])
            }
            RequestKind::Priority { .. } => return (g.state.obj(card).zone.is(ZoneKind::Stack) || !g.state.stack.is_empty(), modes),
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).expect("a legal answer");
    }
}

/// Whether the {W}{R} card in exile is cast with `pool` by the permission `grant` of `player`.
fn cast_from_exile(player: PlayerId, grant: PlayGrant, pool: [u32; 6]) -> bool {
    let (mut g, card) = game(&WHITE_RED, Zone::exile(YOU), pool);
    g.state.permission_push(PlayPermission { what: Playable::Card(card), player, grant, by: Grant::new(card, AbilityRef::default()), turn: 0, timestamp: 0 });
    cast(&mut g, card, false).0
}

const AS_ANY_COLOR: PlayGrant = PlayGrant { colorless_as_any_color: true, ..PlayGrant::CAST };

/// CR 609.4b: two colorless mana pay {W}{R}, one doesn't; mana of a wrong color pays neither symbol; a permission that doesn't say it
/// lets nothing be spent so.
#[test]
fn colorless_mana_pays_colored_symbols_of_the_spell_the_permission_is_for() {
    assert!(cast_from_exile(YOU, AS_ANY_COLOR, [0, 0, 0, 0, 0, 2]), "{{C}}{{C}} pays {{W}}{{R}}");
    assert!(cast_from_exile(YOU, AS_ANY_COLOR, [1, 0, 0, 0, 0, 1]), "{{W}}{{C}} pays {{W}}{{R}}");
    assert!(!cast_from_exile(YOU, AS_ANY_COLOR, [0, 0, 0, 0, 0, 1]), "one mana pays one symbol");
    assert!(!cast_from_exile(YOU, AS_ANY_COLOR, [0, 1, 0, 0, 0, 1]), "blue mana is no colorless mana");
    assert!(!cast_from_exile(YOU, PlayGrant::CAST, [0, 0, 0, 0, 0, 2]), "a plain permission says nothing of mana");
    assert!(!cast_from_exile(THEY, AS_ANY_COLOR, [0, 0, 0, 0, 0, 2]), "it is the other player's");
}

/// Whether casting the {W}{R} card in exile by `AS_ANY_COLOR` looks payable with `pool` and `maker` on your battlefield.
fn looks_payable_with(maker: &'static CardDef, pool: [u32; 6]) -> bool {
    looks_payable_with_all(&[maker], pool)
}

fn looks_payable_with_all(makers: &[&'static CardDef], pool: [u32; 6]) -> bool {
    let (mut g, card) = game(&WHITE_RED, Zone::exile(YOU), pool);
    g.state.permission_push(PlayPermission { what: Playable::Card(card), player: YOU, grant: AS_ANY_COLOR, by: Grant::new(card, AbilityRef::default()), turn: 0, timestamp: 0 });
    for maker in makers {
        let id = g.state.push_obj(Obj::new(g.cards.id_of(maker), YOU, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, id);
    }
    g.state.see_statics();
    let r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("priority first, got {:?}", r.kind) };
    let cast = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).expect("the permission to cast it");
    looks_payable(&Advice::new(&g), YOU, cast)
}

/// CR 609.4b: "to cast that spell" says nothing of the cost of a mana ability activated on the way (CR 605.3a): its {W} takes white
/// mana, and the colorless mana it makes pays for the spell as any color.
#[test]
fn colorless_mana_pays_no_colored_cost_of_a_mana_ability_activated_for_the_spell() {
    assert!(!looks_payable_with(&WELL_FOR_WHITE, [0, 0, 0, 0, 0, 1]), "{{C}} doesn't pay the ability's {{W}}");
    assert!(looks_payable_with(&WELL_FOR_WHITE, [1, 0, 0, 0, 0, 0]), "{{W}} does, and {{C}}{{C}} pays {{W}}{{R}}");
    assert!(looks_payable_with(&WELL_FOR_ANY, [0, 0, 0, 0, 0, 1]), "{{C}} pays the ability's {{1}}");
    assert!(looks_payable_with(&BLEACHER, [0, 2, 0, 0, 0, 0]), "two blue mana made colorless pay {{W}}{{R}}");
    assert!(!looks_payable_with(&BLEACHER, [0, 1, 0, 0, 0, 0]), "one doesn't");
    assert!(!looks_payable_with_all(&[&BLEACHER, &WELL_FOR_WHITE], [0, 1, 0, 0, 0, 0]), "blue mana made colorless doesn't pay the ability's {{W}}");
    assert!(looks_payable_with_all(&[&BLEACHER, &WELL_FOR_ANY], [0, 1, 0, 0, 0, 0]), "it pays the ability's {{1}}");
}

/// Whether `card` in exile is cast by the permission `grant` makes from the card table, with `pool` and with `snow` mana from a snow
/// source; first whether it looked payable, which the cast has to bear out.
fn cast_with_snow(card: &'static CardDef, grant: impl Fn(&CardTable) -> PlayGrant, pool: [u32; 6], snow: [u32; 6]) -> bool {
    let (mut g, card) = game(card, Zone::exile(YOU), pool);
    for (mana, n) in Mana::ALL.into_iter().zip(snow).filter(|&(_, n)| n > 0) {
        g.state.add_mana(YOU, mana, n, ObjectId::NONE, None, ManaLasts::Step, true);
    }
    let grant = grant(g.cards);
    g.state.permission_push(PlayPermission { what: Playable::Card(card), player: YOU, grant, by: Grant::new(card, AbilityRef::default()), turn: 0, timestamp: 0 });
    let r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("priority first, got {:?}", r.kind) };
    let option = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card));
    let looked = option.is_some_and(|o| looks_payable(&Advice::new(&g), YOU, o));
    let done = cast(&mut g, card, false).0;
    assert_eq!(looked, done, "what looked payable");
    done
}

/// CR 609.4b, 107.4h: mana of any type from a snow source pays {W}{R}, other mana doesn't, and no permission that doesn't say so lets
/// it; a color is not colorless (CR 105.1), so snow mana of a color pays no {C}.
#[test]
fn snow_mana_pays_colored_symbols_of_the_spell_the_permission_is_for() {
    const NO: [u32; 6] = [0; 6];
    let snow = |_: &CardTable| PlayGrant { snow_as_any_color: true, ..PlayGrant::CAST };
    assert!(cast_with_snow(&WHITE_RED, snow, NO, [0, 2, 0, 0, 0, 0]));
    assert!(cast_with_snow(&WHITE_RED, snow, NO, [0, 1, 0, 0, 0, 1]));
    assert!(cast_with_snow(&WHITE_RED, snow, [0, 0, 0, 1, 0, 0], [0, 0, 0, 0, 1, 0]), "the red mana as itself");
    assert!(!cast_with_snow(&WHITE_RED, snow, [0, 1, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0]), "one of the two is from no snow source");
    assert!(!cast_with_snow(&WHITE_RED, |_: &CardTable| PlayGrant::CAST, NO, [0, 2, 0, 0, 0, 0]), "a plain permission says nothing of mana");
    assert!(!cast_with_snow(&VOID, snow, NO, [0, 1, 0, 0, 0, 0]));
    assert!(cast_with_snow(&VOID, snow, NO, [0, 0, 0, 0, 0, 1]));
}

/// CR 601.2f: a change of the cost the permission itself makes, one of its card's `lasting_cost_changes`, is part of the total, and so
/// is what the same permission takes off.
#[test]
fn a_permission_changes_the_cost_of_the_spell_cast_by_it() {
    let dearer = |less: u8| move |table: &CardTable| PlayGrant { cost_change: Some((table.id_of(&DEARER), 0)), less, ..PlayGrant::CAST };
    assert!(cast_with_snow(&WHITE_RED, dearer(0), [1, 0, 0, 3, 0, 0], [0; 6]));
    assert!(!cast_with_snow(&WHITE_RED, dearer(0), [1, 0, 0, 2, 0, 0], [0; 6]));
    assert!(cast_with_snow(&WHITE_RED, dearer(1), [1, 0, 0, 2, 0, 0], [0; 6]));
    assert!(!cast_with_snow(&WHITE_RED, dearer(1), [1, 0, 0, 1, 0, 0], [0; 6]));
}

/// The same card in the hand, which no permission is needed for, is not paid with colorless mana.
#[test]
fn colorless_mana_pays_no_colored_symbol_of_another_spell() {
    let (mut g, card) = game(&WHITE_RED, Zone::hand(YOU), [0, 0, 0, 0, 0, 2]);
    assert!(!cast(&mut g, card, false).0);
}

/// CR 106.6, 105.2c, 107.4c: what `ManaRestriction::Colorless` pays for, and `OnlySpellsColorless` of it.
#[test]
fn mana_for_colorless_things_pays_colorless_spells_abilities_of_colorless_permanents_and_costs_with_a_colorless_symbol() {
    let red = ColorSet::of(Color::Red);
    let with_c = CostSymbols::of(&mana("{1}{C}"));
    let without = CostSymbols::of(&mana("{X}{1}{R}"));
    let spell = |colors, symbols| ManaPayment::Spell {
        types: TypeSet::of(&[CardType::Creature]),
        subtypes: SubtypeSet::NONE,
        colors,
        legendary: false,
        mana_value: 2,
        x: false,
        from: ZoneKind::Hand,
        own_card: true,
        commander: false,
        card: ObjectId::NONE,
        flashback: false,
        face_down: false,
        kicked: false,
        freerunning: false,
        devoid: false,
        symbols,
    };
    let ability = |colors, on_battlefield, symbols| ManaPayment::Ability {
        source: TypeSet::of(&[CardType::Creature]),
        subtypes: SubtypeSet::NONE,
        colors,
        on_battlefield,
        equip: false,
        class_level: false,
        power_up: false,
        symbols,
    };
    for (payment, any, spells) in [
        (spell(ColorSet::NONE, without), true, true),
        (spell(red, with_c), true, true),
        (spell(red, without), false, false),
        (ability(ColorSet::NONE, true, without), true, false),
        // A card in a graveyard is no permanent (CR 109.2, 110.1).
        (ability(ColorSet::NONE, false, without), false, false),
        (ability(red, true, without), false, false),
        (ability(red, true, with_c), true, false),
        (ability(red, false, with_c), true, false),
        (ManaPayment::Other { symbols: with_c }, true, false),
        (ManaPayment::OTHER, false, false),
        (ManaPayment::CumulativeUpkeep, false, false),
    ] {
        assert_eq!(ManaRestriction::Colorless.may_pay(&payment), any, "{payment:?}");
        assert_eq!(ManaRestriction::OnlySpellsColorless.may_pay(&payment), spells, "{payment:?}");
    }
}

/// CR 603.3c, 702.33d: not kicked, the ability asks for one mode; kicked, it has both and asks for none.
#[test]
fn a_triggered_ability_of_a_kicked_spell_has_both_modes() {
    for (kicked, asked, gained) in [(false, Some(1), 1), (true, None, 11)] {
        let (mut g, card) = game(&KICKED, Zone::hand(YOU), [0, 0, 0, 0, 0, 2]);
        let life = g.state.player(YOU).life;
        assert_eq!(cast(&mut g, card, kicked), (true, asked), "kicked: {kicked}");
        assert_eq!(g.state.stack.len(), 2, "the ability is above the spell");
        for _ in 0..2 {
            let r = next(&mut g);
            g.answer(r.id, r.player, Answer::Pass).expect("a legal answer");
        }
        next(&mut g);
        assert_eq!(g.state.player(YOU).life, life + gained, "kicked: {kicked}");
    }
}
