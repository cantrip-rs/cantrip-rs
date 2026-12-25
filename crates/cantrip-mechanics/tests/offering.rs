//! "[Quality] offering" (CR 702.48), played on a table of test-only cards: what the sacrificed permanent's mana cost takes off the
//! total, type by type (CR 702.48c, 118.7), against pools of exactly the mana that should be owed and of one less, the choice of
//! what to sacrifice, and that the naive guess of what looks payable (`looks_payable`) says the same as the payment does. The
//! printed cards' scenarios show the timing, the declined offering and the questions as players see them.

use std::sync::OnceLock;

use cantrip_api::*;
use cantrip_mechanics::{lands, offering};
use cantrip_rules::{looks_payable, Advice, Game, Setup};
use cantrip_state::{Frame, FrameKind};

const NAME: &str = "Offering Probe";

/// A {3}{R}{G} creature with Goblin offering.
static PROBE: CardDef = CardDef {
    name: NAME,
    cost: mana("{3}{R}{G}"),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    optional_cost: Some(offering::optional(offering::of_subtype::<{ lands::sub(Subtype::Goblin) }>)),
    labels: &["Cast without offering", "Offering: Sacrifice a Goblin"],
    ..CardDef::BLANK
};

/// The same with a tax of {1} and a reduction of {1} of its own, each judged with the offering's.
static TAXED: CardDef = CardDef { name: "Taxed Probe", own_cost_changes: &[one_more], ..PROBE };
static CHEAPER: CardDef = CardDef { name: "Cheaper Probe", own_cost_changes: &[one_less], ..PROBE };

fn one_more(_: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::more(1)
}

fn one_less(_: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(1)
}

const fn goblin(name: &'static str, cost: &'static str) -> CardDef {
    CardDef {
        name,
        cost: mana(cost),
        types: TypeSet::of(&[CardType::Creature]),
        subtypes: SubtypeSet::of(&[Subtype::Goblin]),
        power: Some(1),
        toughness: Some(1),
        ..CardDef::BLANK
    }
}

static ONE_RED: CardDef = goblin("Goblin 1R", "{1}{R}");
static TWO_RED: CardDef = goblin("Goblin RR", "{R}{R}");
static FIVE_RED: CardDef = goblin("Goblin RRRRR", "{R}{R}{R}{R}{R}");
static TWO_BLACK: CardDef = goblin("Goblin BB", "{B}{B}");
static COLORLESS: CardDef = goblin("Goblin C", "{C}");
static SIX_GENERIC: CardDef = goblin("Goblin 6", "{6}");
static WITH_X: CardDef = goblin("Goblin XR", "{X}{R}");
static HYBRID: CardDef = goblin("Goblin R/G", "{R/G}");
static TWOBRID: CardDef = goblin("Goblin 2/R", "{2/R}");
static PHYREXIAN: CardDef = goblin("Goblin G/P", "{G/P}");
static SNOW: CardDef = goblin("Goblin S", "{S}");
static WHOLE: CardDef = goblin("Goblin 3RG", "{3}{R}{G}");
/// A noncreature permanent of the subtype is a "[quality] permanent" as well.
static KINDRED: CardDef = CardDef { types: TypeSet::of(&[CardType::Kindred, CardType::Enchantment]), power: None, toughness: None, ..goblin("Goblin Rite", "{1}{G}") };
/// No mana cost at all, as a token has none.
static COSTLESS: CardDef = CardDef { has_cost: false, ..goblin("Goblin Costless", "") };
/// A Goblin that is no creature, so its {T} waits for no turn (CR 302.6).
const NO_CREATURE: TypeSet = TypeSet::of(&[CardType::Kindred, CardType::Artifact]);
/// Makes mana by being sacrificed, which leaves nothing to offer; and one that is only tapped for it, which may be offered after.
static BURNING: CardDef = CardDef { abilities: &[mana_ability(SACRIFICE_THIS, add_n(Mana::C, 2), "Sacrifice this creature: Add {C}{C}.")], ..goblin("Goblin Burning", "{1}{R}") };
static TAPPING: CardDef = CardDef { types: NO_CREATURE, power: None, toughness: None, abilities: &[mana_ability(TAP, add_n(Mana::C, 1), "{T}: Add {C}.")], ..goblin("Goblin Tapping", "{1}{R}") };
/// Both: tapped for {C}, or sacrificed for {C}{C}.
static EITHER: CardDef = CardDef {
    types: NO_CREATURE,
    power: None,
    toughness: None,
    abilities: &[mana_ability(TAP, add_n(Mana::C, 1), "{T}: Add {C}."), mana_ability(SACRIFICE_THIS, add_n(Mana::C, 2), "Sacrifice this creature: Add {C}{C}.")],
    ..goblin("Goblin Either", "{1}{R}")
};
/// Another permanent's ability that sacrifices a Goblin for mana (Skirk Prospector's), and one that taps a creature for it.
static ALTAR: CardDef = CardDef {
    name: "Offering Altar",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(sacrifice(1, is_goblin), add_n(Mana::C, 1), "Sacrifice a Goblin: Add {C}.")],
    ..CardDef::BLANK
};
static DRUM: CardDef = CardDef {
    name: "Offering Drum",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(tap_untapped(1, is_goblin), add_n(Mana::C, 1), "Tap an untapped Goblin you control: Add {C}.")],
    ..CardDef::BLANK
};

fn is_goblin(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(Subtype::Goblin)
}

/// "You may pay {2} rather than pay the mana cost for spells you cast", with no word on when (as Fist of Suns has none).
static ANOTHER_WAY: CardDef = CardDef {
    name: "Offering Another Way",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    spell_alternatives: &[SpellAlternative { text: "Pay {2}", applies: yours, cost: InsteadOfManaCost::Mana(mana("{2}")), flash: false, kind: WayKind::Other }],
    ..CardDef::BLANK
};

fn yours(_: &dyn Query, asker: &Asker, _: ObjectId, player: PlayerId) -> bool {
    player == asker.controller
}

/// Not of the quality.
static BEAR: CardDef = CardDef { subtypes: SubtypeSet::of(&[Subtype::Bear]), ..goblin("Bear 1G", "{1}{G}") };

static SOURCE: CardDef = CardDef { name: "Offering Source", has_cost: false, types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
static FILLER: CardDef = CardDef { name: "Offering Filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        CardTable::new([
            &PROBE, &TAXED, &CHEAPER, &ONE_RED, &TWO_RED, &FIVE_RED, &TWO_BLACK, &COLORLESS, &SIX_GENERIC, &WITH_X, &HYBRID, &TWOBRID, &PHYREXIAN, &SNOW, &WHOLE, &KINDRED, &COSTLESS, &BEAR,
            &BURNING, &TAPPING, &EITHER, &ALTAR, &DRUM, &ANOTHER_WAY,            &SOURCE, &FILLER,
        ])
    })
}

const YOU: PlayerId = PlayerId(0);
const THEY: PlayerId = PlayerId(1);

/// A game at priority in the first main phase of `active`'s turn, `YOU` holding `spell`, controlling `permanents`, and with the mana
/// of `pool`, a letter for each, in their pool.
fn at(active: PlayerId, spell: &'static CardDef, permanents: &[(&'static CardDef, PlayerId)], pool: &str) -> Game {
    let table = table();
    let deck = vec![table.id_of(&FILLER); 20];
    let mut game = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    game.verify = true;
    while !game.state.agenda.is_empty() {
        game.state.frame_remove(0);
    }
    game.state.update_turn(|t| {
        t.number = 3;
        t.active = active;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    game.state.update_player(active, |p| p.turn_began = 3);
    game.state.frame_push(Frame::new(FrameKind::Priority));
    let id = game.state.push_obj(Obj::new(table.id_of(spell), YOU, Zone::hand(YOU)));
    game.state.zone_push(Zone::hand(YOU), id);
    for &(card, who) in permanents {
        let id = game.state.push_obj(Obj::new(table.id_of(card), who, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
    }
    let source = game.state.push_obj(Obj::new(table.id_of(&SOURCE), YOU, Zone::BATTLEFIELD));
    game.state.zone_push(Zone::BATTLEFIELD, source);
    for letter in pool.chars() {
        let mana = match letter {
            'B' => Mana::B,
            'R' => Mana::R,
            'G' => Mana::G,
            'C' => Mana::C,
            other => panic!("no mana {other}"),
        };
        game.state.add_mana(YOU, mana, 1, source, None, ManaLasts::Step, false);
    }
    game.state.see_statics();
    game.run();
    game
}

/// Casts the one spell on offer, offering `offer` (none: declining): whether the cast could be finished, and what the naive guess
/// (`looks_payable`) said of it. A cast given up has everything back where it was (CR 734.1).
fn cast(game: &mut Game, offer: Option<&'static CardDef>) -> (bool, bool) {
    cast_by(game, offer, None, &[])
}

/// `cast`, for the alternative cost `instead` names (none: its mana cost), and activating the mana ability at each place of
/// `mana` (the permanent, which of its abilities) as it is paid for, before anything is paid (CR 601.2g).
fn cast_by(game: &mut Game, offer: Option<&'static CardDef>, instead: Option<&'static CardDef>, mana: &[(&'static CardDef, u8)]) -> (bool, bool) {
    let mut mana = mana.iter();
    let request = game.pending().cloned().unwrap();
    let RequestKind::Priority { options } = &request.kind else { panic!("{request:?}") };
    let option = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.paid_by.map(|by| game.name(by.object)) == instead.map(|by| by.name)).expect("the cast is on offer").clone();
    let looks = looks_payable(&Advice::new(game), YOU, &option);
    let before = battlefield(game);
    game.answer(request.id, YOU, Answer::Act(Action::of(&option))).unwrap();
    for _ in 0..30 {
        game.run();
        let request = game.pending().cloned().unwrap();
        let answer = match &request.kind {
            // Which half of a hybrid symbol the reduction is by (CR 118.7e): the one that leaves what can be paid.
            RequestKind::ChooseModes { modes, affordable, .. } if matches!(modes[0], Label::ReduceAs(..) | Label::ReduceGeneric(_)) => {
                Answer::Modes(affordable.clone())
            }
            RequestKind::ChooseModes { additional_cost: true, .. } => Answer::Modes(vec![u8::from(offer.is_some())]),
            RequestKind::ChooseCards { cards, .. } => {
                let name = offer.expect("nothing is chosen unless something is offered").name;
                Answer::Cards(vec![*cards.iter().find(|&&id| game.name(id) == name).expect("it may be offered")])
            }
            RequestKind::PayCosts { options, .. } => {
                let ability = mana.next().map(|&(by, index)| {
                    let of = |o: &&ActionOption| o.kind == ActionKind::ActivateAbility && o.index == index && o.source.is_some_and(|s| game.name(s) == by.name);
                    options.iter().find(of).expect("the mana ability may be activated")
                });
                let on = ability
                    .or_else(|| options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)))
                    .or_else(|| options.iter().find(|o| o.kind == ActionKind::CancelCasting));
                let on = on.expect("a way on");
                // What a mana ability sacrifices or taps besides its source is chosen as it is activated.
                Answer::Act(Action { targets: on.target_candidates.iter().copied().take(on.targets_required as usize).collect(), ..Action::of(on) })
            }
            RequestKind::Priority { .. } => {
                let made = !game.state.stack.is_empty();
                if !made {
                    assert_eq!(battlefield(game), before, "nothing was sacrificed");
                }
                return (made, looks);
            }
            other => panic!("unexpected question {other:?}"),
        };
        game.answer(request.id, request.player, answer).unwrap();
    }
    panic!("the cast did not finish");
}

fn battlefield(game: &Game) -> Vec<&'static str> {
    game.state.battlefield().iter().map(|&id| game.name(id)).collect()
}

/// `spell` cast on the other player's turn by sacrificing `offered` costs `owed`, a letter for each mana: that pool pays it and is
/// emptied, and without any one of its mana it can't be paid. The naive guess says so each time.
fn costs(spell: &'static CardDef, offered: &'static CardDef, owed: &str) {
    let mut game = at(THEY, spell, &[(offered, YOU)], owed);
    assert_eq!(cast(&mut game, Some(offered)), (true, true), "{} for {owed}, offering {}", spell.name, offered.name);
    assert!(!battlefield(&game).contains(&offered.name), "{} is sacrificed", offered.name);
    assert_eq!(game.state.player(YOU).pool.total(), 0, "{owed} is all spent");
    let object = game.state.stack.last().expect("on the stack").object;
    assert_eq!(game.mana_value(object), 5, "the mana value is still the card's (CR 202.3)");
    for at_ in 0..owed.len() {
        let mut less = owed.to_string();
        less.remove(at_);
        let mut game = at(THEY, spell, &[(offered, YOU)], &less);
        assert_eq!(cast(&mut game, Some(offered)), (false, false), "{} for {less}, offering {}", spell.name, offered.name);
    }
}

/// Generic mana reduces generic, colored mana its own color (CR 702.48c): {3}{R}{G} less {1}{R} is {2}{G}.
#[test]
fn each_kind_of_mana_reduces_its_own() {
    costs(&PROBE, &ONE_RED, "CCG");
    costs(&PROBE, &KINDRED, "CCR");
    costs(&PROBE, &WHOLE, "");
}

/// Colored mana beyond what the spell asks of that color reduces the generic mana (CR 702.48c, 118.7c), and colorless mana
/// that the spell doesn't ask for does too (CR 118.7d).
#[test]
fn an_excess_of_colored_or_colorless_mana_reduces_generic_mana() {
    costs(&PROBE, &TWO_RED, "CCG");
    costs(&PROBE, &TWO_BLACK, "CRG");
    costs(&PROBE, &COLORLESS, "CCRG");
}

/// What is left over beyond the generic mana takes off nothing more: {G} stays owed after five red mana, {R}{G} after six generic
/// (CR 118.7a: a reduction in generic mana never touches colored mana).
#[test]
fn a_reduction_beyond_the_generic_mana_leaves_the_colored_mana_owed() {
    costs(&PROBE, &FIVE_RED, "G");
    costs(&PROBE, &SIX_GENERIC, "RG");
}

/// {X} of a permanent is 0 (CR 107.3g), and a permanent with no mana cost takes nothing off, though it still buys the timing.
#[test]
fn an_x_and_a_missing_mana_cost_take_nothing_off() {
    costs(&PROBE, &WITH_X, "CCCG");
    costs(&PROBE, &COSTLESS, "CCCRG");
}

/// A hybrid symbol reduces by the half the caster chooses (CR 118.7e), a Phyrexian one by its color (CR 118.7f) and a snow one by
/// generic mana (CR 118.7g).
#[test]
fn hybrid_phyrexian_and_snow_symbols_reduce_as_cr_118_7_says() {
    costs(&PROBE, &HYBRID, "CCCG");
    costs(&PROBE, &HYBRID, "CCCR");
    costs(&PROBE, &TWOBRID, "CCCG");
    costs(&PROBE, &TWOBRID, "CRG");
    costs(&PROBE, &PHYREXIAN, "CCCR");
    costs(&PROBE, &SNOW, "CCRG");
}

/// The offering's reduction is taken with the other changes: increases first, then every reduction (CR 601.2f).
#[test]
fn a_tax_and_another_reduction_combine_with_the_offering() {
    costs(&TAXED, &ONE_RED, "CCCG");
    costs(&CHEAPER, &ONE_RED, "CG");
    // {4}{R}{G} less six generic mana: the tax is generic mana the offering may take off.
    costs(&TAXED, &SIX_GENERIC, "RG");
}

/// On another player's turn the cast needs an offering: one that isn't there, isn't of the quality or is an opponent's is none,
/// however much mana there is (CR 702.48a, 701.21a).
#[test]
fn without_a_permanent_of_the_quality_it_is_not_cast_at_instant_speed() {
    for permanents in [&[][..], &[(&BEAR, YOU)], &[(&ONE_RED, THEY)]] {
        let mut game = at(THEY, &PROBE, permanents, "RRRRGGGGCCCC");
        assert_eq!(cast(&mut game, None), (false, false));
        // In its caster's own main phase it is cast all the same, for its whole cost.
        let mut game = at(YOU, &PROBE, permanents, "CCCRG");
        assert_eq!(cast(&mut game, None), (true, true));
    }
}

/// When a sorcery could be cast, the sacrifice is the caster's to make or not (CR 702.48a: "you may").
#[test]
fn at_sorcery_speed_the_offering_may_be_declined() {
    let mut game = at(YOU, &PROBE, &[(&ONE_RED, YOU)], "CCCRG");
    assert_eq!(cast(&mut game, None), (true, true));
    assert!(battlefield(&game).contains(&ONE_RED.name), "declined: nothing is sacrificed");
    assert_eq!(game.state.player(YOU).pool.total(), 0, "and the whole cost is paid");

    // With too little mana for that it looks payable by the offering alone, and is.
    let mut game = at(YOU, &PROBE, &[(&ONE_RED, YOU)], "CCG");
    assert_eq!(cast(&mut game, Some(&ONE_RED)), (true, true));
    // Declined there, it can't be paid, and it is taken back.
    let mut game = at(YOU, &PROBE, &[(&ONE_RED, YOU)], "CCG");
    assert_eq!(cast(&mut game, None), (false, true));
}

/// Which permanent is the caster's choice (CR 702.48b), and the reduction is that one's: the guess looks for one that will do.
#[test]
fn the_reduction_is_that_of_the_permanent_chosen() {
    let both = [(&COSTLESS, YOU), (&ONE_RED, YOU)];
    let mut game = at(THEY, &PROBE, &both, "CCG");
    assert_eq!(cast(&mut game, Some(&ONE_RED)), (true, true));
    assert!(battlefield(&game).contains(&COSTLESS.name));
    let mut game = at(THEY, &PROBE, &both, "CCG");
    assert_eq!(cast(&mut game, Some(&COSTLESS)), (false, true), "the other takes nothing off");
}

/// One permanent isn't both sacrificed for mana and offered (CR 601.2g-h): the guess counts it once, by its own ability or
/// another permanent's, and the attempt that spends it so is taken back.
#[test]
fn a_permanent_sacrificed_for_mana_is_not_offered_too() {
    // {2}{G} is left with it offered: {G} and its own {C}{C} would pay that, were it still there.
    let mut game = at(THEY, &PROBE, &[(&BURNING, YOU)], "G");
    assert_eq!(cast(&mut game, Some(&BURNING)), (false, false));
    let mut game = at(THEY, &PROBE, &[(&BURNING, YOU)], "G");
    assert_eq!(cast_by(&mut game, Some(&BURNING), None, &[(&BURNING, 0)]), (false, false), "sacrificed for mana, it can't be sacrificed again");
    let mut game = at(THEY, &PROBE, &[(&BURNING, YOU)], "CCG");
    assert_eq!(cast(&mut game, Some(&BURNING)), (true, true), "its mana isn't needed");

    let mut game = at(THEY, &PROBE, &[(&ONE_RED, YOU), (&ALTAR, YOU)], "CG");
    assert_eq!(cast_by(&mut game, Some(&ONE_RED), None, &[(&ALTAR, 0)]), (false, false));
    // With a second Goblin, one makes the mana and the other is offered.
    let mut game = at(THEY, &PROBE, &[(&ONE_RED, YOU), (&BURNING, YOU)], "G");
    assert_eq!(cast_by(&mut game, Some(&ONE_RED), None, &[(&BURNING, 0)]), (true, true));
}

/// A permanent tapped for mana is there still, and may be offered (CR 601.2g-h): by its own ability, by one of two it has, or by
/// another permanent's.
#[test]
fn a_permanent_tapped_for_mana_may_be_offered() {
    let mut game = at(THEY, &PROBE, &[(&TAPPING, YOU)], "CG");
    assert_eq!(cast_by(&mut game, Some(&TAPPING), None, &[(&TAPPING, 0)]), (true, true));
    let mut game = at(THEY, &PROBE, &[(&EITHER, YOU)], "CG");
    assert_eq!(cast_by(&mut game, Some(&EITHER), None, &[(&EITHER, 0)]), (true, true));
    let mut game = at(THEY, &PROBE, &[(&BURNING, YOU), (&DRUM, YOU)], "CG");
    assert_eq!(cast_by(&mut game, Some(&BURNING), None, &[(&DRUM, 0)]), (true, true));
}

/// Offering is an additional cost (CR 702.48a, 118.8), paid with an alternative cost another permanent gives as with the mana
/// cost (CR 118.9d), and it lets that cast be made at instant speed too: owed on another player's turn, and taken off what is
/// paid.
#[test]
fn an_alternative_cost_is_paid_at_instant_speed_with_an_offering() {
    let mut game = at(THEY, &PROBE, &[(&ONE_RED, YOU), (&ANOTHER_WAY, YOU)], "");
    assert_eq!(cast_by(&mut game, Some(&ONE_RED), Some(&ANOTHER_WAY), &[]), (true, true), "{{2}} less {{1}}{{R}}");
    assert!(!battlefield(&game).contains(&ONE_RED.name), "the offering is owed");
    let mut game = at(THEY, &PROBE, &[(&WITH_X, YOU), (&ANOTHER_WAY, YOU)], "");
    assert_eq!(cast_by(&mut game, Some(&WITH_X), Some(&ANOTHER_WAY), &[]), (false, false), "{{2}} less {{R}}");
    let mut game = at(THEY, &PROBE, &[(&ANOTHER_WAY, YOU)], "CC");
    assert_eq!(cast_by(&mut game, None, Some(&ANOTHER_WAY), &[]), (false, false), "nothing to offer");
}
