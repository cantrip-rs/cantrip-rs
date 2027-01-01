//! Protection from a creature type and from a mana value (CR 702.16a-f): what the creature that has it can't be - the target of,
//! equipped by, blocked by, dealt damage by - judged against a source of that type or of that mana value, over test cards. The
//! Equipment path (CR 702.16d) is here because no printed Equipment is a creature type that a printed protection names. Those
//! qualities, protection from colored spells and protection from a number of colors granted by a resolved effect in layer 6 are here
//! too (Concerted Effort).

use crate::{Game, Setup};
use cantrip_api::*;

fn itself(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected
}

fn from_dragons(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protect_rarely(|rare| rare.subtypes = rare.subtypes.with(Subtype::Dragon));
}

fn from_mana_value_three_or_more(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protect_rarely(|rare| rare.mana_values = ManaValueSet::at_least(3));
}

const DRAGON_WARDED_STATICS: &[StaticDef] = &[static_ability(Layer::Ability, itself, from_dragons, "Protection from Dragons")];
const VALUE_WARDED_STATICS: &[StaticDef] = &[static_ability(Layer::Ability, itself, from_mana_value_three_or_more, "Protection from mana value 3 or greater")];

static PLAIN_CREATURE: CardDef = CardDef {
    name: "Plain Test Creature",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};
/// A colored instant, as a spell on the stack is judged.
static RED_INSTANT: CardDef = CardDef {
    name: "Red Test Instant",
    cost: ManaCost { generic: 1, ..ManaCost::ZERO },
    types: TypeSet::of(&[CardType::Instant]),
    colors: Some(ColorSet::of(Color::Red)),
    ..CardDef::BLANK
};
/// A creature of each number of colors that "multicolored" (CR 105.2b) tells apart: one, two and five.
const fn colored(name: &'static str, colors: ColorSet) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), colors: Some(colors), ..CardDef::BLANK }
}
static ONE_COLOR: CardDef = colored("One Color Test Creature", ColorSet::of(Color::Red));
static TWO_COLORS: CardDef = colored("Two Colors Test Creature", ColorSet(1 << Color::Red as u8 | 1 << Color::White as u8));
static FIVE_COLORS: CardDef = colored("Five Colors Test Creature", ColorSet(0b11111));
static DRAGON_WARDED: CardDef = CardDef {
    name: "Dragon Warded Test Creature",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    statics: DRAGON_WARDED_STATICS,
    ..CardDef::BLANK
};
static VALUE_WARDED: CardDef = CardDef {
    name: "Value Warded Test Creature",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    statics: VALUE_WARDED_STATICS,
    ..CardDef::BLANK
};
/// An Equipment that is a Dragon, as a text-changed or changeling one would be.
static DRAGON_EQUIPMENT: CardDef = CardDef {
    name: "Dragon Test Equipment",
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment, Subtype::Dragon]),
    ..CardDef::BLANK
};
static PLAIN_EQUIPMENT: CardDef = CardDef {
    name: "Plain Test Equipment",
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    ..CardDef::BLANK
};
/// Equipment with mana value 3, and one with 2.
static COSTLY_EQUIPMENT: CardDef = CardDef {
    name: "Costly Test Equipment",
    cost: ManaCost { generic: 3, ..ManaCost::ZERO },
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    ..CardDef::BLANK
};
static CHEAP_EQUIPMENT: CardDef = CardDef {
    name: "Cheap Test Equipment",
    cost: ManaCost { generic: 2, ..ManaCost::ZERO },
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([
            &DRAGON_WARDED,
            &VALUE_WARDED,
            &DRAGON_EQUIPMENT,
            &PLAIN_EQUIPMENT,
            &COSTLY_EQUIPMENT,
            &CHEAP_EQUIPMENT,
            &PLAIN_CREATURE,
            &RED_INSTANT,
            &ONE_COLOR,
            &TWO_COLORS,
            &FIVE_COLORS,
        ])));
    Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() })
}

fn put(game: &mut Game, def: &'static CardDef, player: u8) -> ObjectId {
    let mut obj = Obj::new(game.cards.id_of(def), PlayerId(player), Zone::BATTLEFIELD);
    obj.timestamp = game.state.timestamp();
    let id = game.state.push_obj(obj);
    game.state.zone_push(Zone::BATTLEFIELD, id);
    // As a move onto the battlefield does (`ops::note_statics`): the layers look for static sources once any has arrived.
    if !def.statics.is_empty() {
        game.state.see_statics();
    }
    id
}

#[test]
fn a_dragon_equipment_can_not_equip_a_creature_with_protection_from_dragons_but_any_other_can() {
    let mut game = game();
    let host = put(&mut game, &DRAGON_WARDED, 0);
    let dragon = put(&mut game, &DRAGON_EQUIPMENT, 1);
    let plain = put(&mut game, &PLAIN_EQUIPMENT, 1);
    let cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let q: &dyn Query = &cx;
    assert!(q.chars(host).rare_protections().subtypes.has(Subtype::Dragon));
    assert!(!crate::attach::host_allows(&cx, dragon, host, true), "a Dragon can't equip it (CR 702.16d)");
    assert!(crate::attach::host_allows(&cx, plain, host, true), "a non-Dragon Equipment can");
}

#[test]
fn an_equipment_of_mana_value_three_can_not_equip_a_creature_with_protection_from_mana_value_three_or_greater() {
    let mut game = game();
    let host = put(&mut game, &VALUE_WARDED, 0);
    let costly = put(&mut game, &COSTLY_EQUIPMENT, 1);
    let cheap = put(&mut game, &CHEAP_EQUIPMENT, 1);
    let cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let q: &dyn Query = &cx;
    assert_eq!(q.chars(host).rare_protections().mana_values, ManaValueSet::at_least(3));
    assert!(!crate::attach::host_allows(&cx, costly, host, true), "mana value 3 is covered (CR 702.16d)");
    assert!(crate::attach::host_allows(&cx, cheap, host, true), "mana value 2 is not");
}

fn grant(game: &mut Game, affected: ObjectId, kind: EffectKind) {
    let timestamp = game.state.timestamp();
    game.state.effect_push(ContinuousEffect {
        source: affected,
        controller: PlayerId(0),
        timestamp,
        affected,
        kind,
        duration: Duration::Indefinite,
        words: Words::NONE,
    });
}

#[test]
fn a_resolved_effect_grants_protection_from_a_subtype_a_mana_value_and_colored_spells_in_layer_6() {
    let mut game = game();
    let bear = put(&mut game, &PLAIN_CREATURE, 0);
    let dragon = put(&mut game, &DRAGON_EQUIPMENT, 1);
    let plain = put(&mut game, &PLAIN_EQUIPMENT, 1);
    let costly = put(&mut game, &COSTLY_EQUIPMENT, 1);
    let cheap = put(&mut game, &CHEAP_EQUIPMENT, 1);
    let mut obj = Obj::new(game.cards.id_of(&RED_INSTANT), PlayerId(1), Zone::STACK);
    obj.timestamp = game.state.timestamp();
    let spell = game.state.push_obj(obj);
    game.state.zone_push(Zone::STACK, spell);
    grant(&mut game, bear, EffectKind::ProtectionFromSubtype(Subtype::Dragon));
    grant(&mut game, bear, EffectKind::ProtectionFromSubtype(Subtype::Demon));
    // Two instances (CR 702.16j): together they cover what either does.
    grant(&mut game, bear, EffectKind::ProtectionFromManaValues(ManaValueSet::at_least(5)));
    grant(&mut game, bear, EffectKind::ProtectionFromManaValues(ManaValueSet::at_least(3)));
    grant(&mut game, bear, EffectKind::ProtectionFromColoredSpells);
    let cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let q: &dyn Query = &cx;
    let c = q.chars(bear);
    assert!(c.rare_protections().subtypes.has(Subtype::Dragon) && c.rare_protections().subtypes.has(Subtype::Demon), "each subtype instance adds its own");
    assert_eq!(c.rare_protections().mana_values, ManaValueSet::at_least(3), "mana value 3 or greater and 5 or greater cover 3 or greater together");
    assert!(c.protection_colored_spells);
    let judged = |source: ObjectId| q.chars(bear).protected_from_by(&q.chars(source), || q.mana_value(source), PlayerId(1));
    assert!(judged(dragon) && !judged(plain), "a Dragon source is covered");
    assert!(judged(costly) && !judged(cheap), "mana value 3 is covered, 2 is not");
    assert!(judged(spell), "a red spell is covered by protection from colored spells");
}

#[test]
fn losing_all_abilities_takes_granted_protection_from_a_subtype_a_mana_value_and_colored_spells() {
    let mut game = game();
    let bear = put(&mut game, &PLAIN_CREATURE, 0);
    grant(&mut game, bear, EffectKind::ProtectionFromSubtype(Subtype::Dragon));
    grant(&mut game, bear, EffectKind::ProtectionFromManaValues(ManaValueSet::at_least(3)));
    grant(&mut game, bear, EffectKind::ProtectionFromColoredSpells);
    grant(&mut game, bear, EffectKind::LoseAllAbilities);
    let cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let q: &dyn Query = &cx;
    assert!(!q.chars(bear).has_protection(), "CR 613.1f: what is granted before the loss goes with it");
}

#[test]
fn protection_from_a_number_of_colors_covers_the_sources_of_it_and_goes_with_all_abilities() {
    use ProtectionQuality::{Colorless, Monocolored, Multicolored};
    let mut game = game();
    let sources = [&PLAIN_CREATURE, &ONE_COLOR, &TWO_COLORS, &FIVE_COLORS].map(|def| put(&mut game, def, 1));
    // From colorless, from one color, from two colors, from five colors (CR 105.2a-c).
    let cases: [(&[ColorCounts], [bool; 4]); 5] = [
        (&[], [false, false, false, false]),
        (&[ColorCounts::COLORLESS], [true, false, false, false]),
        (&[ColorCounts::MONOCOLORED], [false, true, false, false]),
        (&[ColorCounts::MULTICOLORED], [false, false, true, true]),
        // Two abilities, each adding its own (CR 702.16g).
        (&[ColorCounts::COLORLESS, ColorCounts::MULTICOLORED], [true, false, true, true]),
    ];
    let given = cases.map(|(counts, _)| {
        let [kept, lost] = [0, 1].map(|_| put(&mut game, &PLAIN_CREATURE, 0));
        for &c in counts {
            grant(&mut game, kept, EffectKind::ProtectionFromColorCounts(c));
            grant(&mut game, lost, EffectKind::ProtectionFromColorCounts(c));
        }
        grant(&mut game, lost, EffectKind::LoseAllAbilities);
        (kept, lost)
    });
    let cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let q: &dyn Query = &cx;
    for ((kept, lost), (counts, expected)) in given.into_iter().zip(cases) {
        assert_eq!(q.chars(kept).has_protection(), !counts.is_empty(), "{counts:?}");
        assert!(!q.chars(lost).has_protection(), "CR 613.1f: what is granted before the loss goes with it");
        let judged = sources.map(|source| q.chars(kept).protected_from_by(&q.chars(source), || q.mana_value(source), PlayerId(1)));
        assert_eq!(judged, expected, "{counts:?} from colorless, one color, two colors, five colors (CR 105.2)");
        // Each is a quality of its own (CR 702.16h), what a prevention effect is told apart by.
        let qualities = sources.map(|source| q.chars(kept).protections_from(&q.chars(source), q.mana_value(source), PlayerId(1)));
        for ((found, covered), quality) in qualities.into_iter().zip(expected).zip([Colorless, Monocolored, Multicolored, Multicolored]) {
            assert_eq!(found, if covered { vec![quality] } else { vec![] }, "{counts:?}");
        }
    }
}

#[test]
fn damage_targeting_and_blocking_read_the_same_judgment_of_a_source_by_type_and_mana_value() {
    let mut game = game();
    let dragon_host = put(&mut game, &DRAGON_WARDED, 0);
    let value_host = put(&mut game, &VALUE_WARDED, 0);
    let dragon = put(&mut game, &DRAGON_EQUIPMENT, 1);
    let plain = put(&mut game, &PLAIN_EQUIPMENT, 1);
    let costly = put(&mut game, &COSTLY_EQUIPMENT, 1);
    let cheap = put(&mut game, &CHEAP_EQUIPMENT, 1);
    let cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let q: &dyn Query = &cx;
    let judged = |host: ObjectId, source: ObjectId| q.chars(host).protected_from_by(&q.chars(source), || q.mana_value(source), PlayerId(1));
    assert!(judged(dragon_host, dragon) && !judged(dragon_host, plain), "a Dragon source is covered, another type is not");
    assert!(!judged(dragon_host, costly), "mana value is not what protection from Dragons reads");
    assert!(judged(value_host, costly) && !judged(value_host, cheap), "mana value 3 is covered, 2 is not");
    assert!(!judged(value_host, dragon), "a Dragon type is not what protection from a mana value reads");
}

/// "Protection from non-Dragon creatures" (CR 702.16a): a creature that isn't a Dragon is covered; a Dragon creature is not, nor
/// is what isn't a creature. Two instances each cover what lacks their own type, so a creature needs both to be free of them.
#[test]
fn protection_from_creatures_without_a_subtype_covers_only_creatures_that_lack_it() {
    static DRAGON: CardDef = CardDef {
        name: "Dragon Test Creature",
        types: TypeSet::of(&[CardType::Creature]),
        subtypes: SubtypeSet::of(&[Subtype::Dragon]),
        power: Some(2),
        toughness: Some(2),
        ..CardDef::BLANK
    };
    static BOTH: CardDef = CardDef { name: "Demon Dragon Test Creature", subtypes: SubtypeSet::of(&[Subtype::Demon, Subtype::Dragon]), ..DRAGON };
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PLAIN_CREATURE, &PLAIN_EQUIPMENT, &DRAGON, &BOTH])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let host = put(&mut game, &PLAIN_CREATURE, 0);
    let [plain, equipment, dragon, both] = [&PLAIN_CREATURE, &PLAIN_EQUIPMENT, &DRAGON, &BOTH].map(|def| put(&mut game, def, 1));
    let judged = |game: &mut Game, source: ObjectId| {
        let cx = crate::Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let q: &dyn Query = &cx;
        q.chars(host).protected_from_by(&q.chars(source), || q.mana_value(source), PlayerId(1))
    };
    grant(&mut game, host, EffectKind::ProtectionFromCreaturesWithout(Subtype::Dragon));
    assert!(judged(&mut game, plain), "a creature that isn't a Dragon is covered");
    assert!(!judged(&mut game, dragon) && !judged(&mut game, both), "a Dragon creature is not");
    assert!(!judged(&mut game, equipment), "an Equipment is no creature, whatever types it lacks");
    grant(&mut game, host, EffectKind::ProtectionFromCreaturesWithout(Subtype::Demon));
    assert!(judged(&mut game, dragon) && !judged(&mut game, both), "the second instance covers what is no Demon");
    grant(&mut game, host, EffectKind::LoseAllAbilities);
    assert!(!judged(&mut game, plain), "CR 613.1f: what is granted before the loss goes with it");
}

/// Protection from creatures of a subtype (CR 702.16a, Riders of Gavony's "creatures of the chosen type"): a source with the subtype
/// that is no creature, a Kindred card, is not covered, as protection from the subtype itself would cover it.
#[test]
fn protection_from_creatures_of_a_subtype_covers_creatures_alone() {
    static DRAGON: CardDef = CardDef { name: "Dragon Test Creature", subtypes: SubtypeSet::of(&[Subtype::Dragon]), ..PLAIN_CREATURE };
    static KINDRED: CardDef = CardDef {
        name: "Kindred Dragon Test Enchantment",
        types: TypeSet::of(&[CardType::Kindred, CardType::Enchantment]),
        subtypes: SubtypeSet::of(&[Subtype::Dragon]),
        ..CardDef::BLANK
    };
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PLAIN_CREATURE, &DRAGON, &KINDRED])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let [of_creatures, of_type] = [(); 2].map(|()| put(&mut game, &PLAIN_CREATURE, 0));
    let [plain, dragon, kindred] = [&PLAIN_CREATURE, &DRAGON, &KINDRED].map(|def| put(&mut game, def, 1));
    grant(&mut game, of_creatures, EffectKind::ProtectionFromCreaturesOf(Subtype::Dragon));
    grant(&mut game, of_type, EffectKind::ProtectionFromSubtype(Subtype::Dragon));
    let covered = |host: ObjectId, source: ObjectId| {
        let source = game.chars(source);
        let by = game.chars(host).protections_from(&source, 0, PlayerId(1));
        assert_eq!(game.chars(host).protected_from(&source, || 0), !by.is_empty(), "the one answer, and the qualities it is from");
        !by.is_empty()
    };
    assert_eq!([plain, dragon, kindred].map(|source| covered(of_creatures, source)), [false, true, false]);
    assert_eq!([plain, dragon, kindred].map(|source| covered(of_type, source)), [false, true, true]);
}

/// Protection from snow (CR 702.16a): a source with the snow supertype is covered and one without it is not; what
/// is granted goes with every ability before it (CR 613.1f).
#[test]
fn protection_from_snow_covers_snow_sources_and_goes_with_all_abilities() {
    static SNOW_CREATURE: CardDef = CardDef { name: "Snow Test Creature", supertypes: Supertypes { basic: false, legendary: false, snow: true, world: false }, ..PLAIN_CREATURE };
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PLAIN_CREATURE, &SNOW_CREATURE])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let bear = put(&mut game, &PLAIN_CREATURE, 0);
    let lost = put(&mut game, &PLAIN_CREATURE, 0);
    let sources = [&PLAIN_CREATURE, &SNOW_CREATURE].map(|def| put(&mut game, def, 1));
    grant(&mut game, bear, EffectKind::ProtectionFromSnow);
    grant(&mut game, lost, EffectKind::ProtectionFromSnow);
    grant(&mut game, lost, EffectKind::LoseAllAbilities);
    let cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let q: &dyn Query = &cx;
    assert!(q.chars(bear).has_protection() && !q.chars(lost).has_protection(), "CR 613.1f: what is granted before the loss goes with it");
    let judged = sources.map(|source| q.chars(bear).protected_from_by(&q.chars(source), || q.mana_value(source), PlayerId(1)));
    assert_eq!(judged, [false, true], "only the snow source is covered");
}

/// Protection from permanents with corruption counters on them (CR 702.16a): a permanent with one is covered as long as it has it,
/// one with another counter and a card with none are not, and what is covered is still covered as it last was (CR 608.2h).
#[test]
fn protection_from_corrupted_permanents_follows_their_counters_and_what_they_last_were() {
    fn from_corrupted(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
        chars.protection_corrupted = true;
    }
    static WARDED: CardDef = CardDef {
        name: "Corruption Warded Test Creature",
        statics: &[static_ability(Layer::Ability, itself, from_corrupted, "Protection from permanents with corruption counters on them")],
        ..PLAIN_CREATURE
    };
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PLAIN_CREATURE, &WARDED])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let warded = put(&mut game, &WARDED, 0);
    let lost = put(&mut game, &WARDED, 0);
    grant(&mut game, lost, EffectKind::LoseAllAbilities);
    // The same protection, granted by an effect (Concerted Effort), is an ability it can lose too.
    let granted = put(&mut game, &PLAIN_CREATURE, 0);
    grant(&mut game, granted, EffectKind::ProtectionFromCorrupted);
    grant(&mut game, lost, EffectKind::ProtectionFromCorrupted);
    grant(&mut game, lost, EffectKind::LoseAllAbilities);
    let sources = [0, 1, 2].map(|_| put(&mut game, &PLAIN_CREATURE, 1));
    let mut cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: Some(PlayerId(0)), producing: None, reached: None };
    let judged = |q: &dyn Query, by: ObjectId| sources.map(|source| q.chars(by).protected_from_by(&q.chars(source), || q.mana_value(source), PlayerId(1)));
    assert_eq!(judged(&cx, warded), [false; 3], "no permanent has a counter yet");
    let g: &mut dyn cantrip_api::Game = &mut cx;
    g.add_counters(sources[0], CounterKind::Corruption, 1);
    g.add_counters(sources[1], CounterKind::Charge, 1);
    assert_eq!(judged(&cx, warded), [true, false, false], "only the one with a corruption counter is covered");
    assert_eq!(judged(&cx, granted), [true, false, false], "granted, it covers the same");
    assert_eq!(judged(&cx, lost), [false; 3], "CR 613.1f: the protection is lost with every ability");
    let g: &mut dyn cantrip_api::Game = &mut cx;
    g.exile(sources[0]);
    assert_eq!(judged(&cx, warded), [true, false, false], "CR 608.2h: it is as it last was");
}

/// Protection from Ring-bearers (CR 702.16a, 701.54b): any player's Ring-bearer is covered for as long as it has the designation,
/// printed or granted, and one that left the battlefield is as it last was there (CR 608.2h).
#[test]
fn protection_from_ring_bearers_follows_the_designation_and_what_they_last_were() {
    fn from_ring_bearers(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
        chars.protection_ring_bearers = true;
    }
    static WARDED: CardDef = CardDef {
        name: "Ring-bearer Warded Test Creature",
        statics: &[static_ability(Layer::Ability, itself, from_ring_bearers, "Protection from Ring-bearers")],
        ..PLAIN_CREATURE
    };
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PLAIN_CREATURE, &WARDED])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let warded = put(&mut game, &WARDED, 0);
    let granted = put(&mut game, &PLAIN_CREATURE, 0);
    grant(&mut game, granted, EffectKind::ProtectionFromRingBearers);
    let lost = put(&mut game, &WARDED, 0);
    grant(&mut game, lost, EffectKind::ProtectionFromRingBearers);
    grant(&mut game, lost, EffectKind::LoseAllAbilities);
    // One of its controller's own, one of an opponent's, and one that is none.
    let sources = [0, 1, 1].map(|player| put(&mut game, &PLAIN_CREATURE, player));
    let mut cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: Some(PlayerId(0)), producing: None, reached: None };
    let judged = |q: &dyn Query, by: ObjectId| sources.map(|source| q.chars(by).protected_from_by(&q.chars(source), || q.mana_value(source), PlayerId(1)));
    assert_eq!(judged(&cx, warded), [false; 3], "nothing is a Ring-bearer yet");
    for bearer in &sources[..2] {
        cx.st().update_obj(*bearer, |o| o.marks.ring_bearer = true);
    }
    assert_eq!(judged(&cx, warded), [true, true, false], "either player's Ring-bearer is covered");
    assert_eq!(judged(&cx, granted), [true, true, false], "granted, it covers the same");
    assert_eq!(judged(&cx, lost), [false; 3], "CR 613.1f: the protection is lost with every ability");
    cx.st().update_obj(sources[0], |o| o.marks.ring_bearer = false);
    let g: &mut dyn cantrip_api::Game = &mut cx;
    g.exile(sources[1]);
    assert_eq!(judged(&cx, warded), [false, true, false], "the first is none any more; CR 608.2h: the second is as it last was");
}

/// "Protection from instant spells" (Devoted Caretaker) covers an instant on the stack, and neither that card anywhere else, whose
/// abilities are no spells (CR 112.1), nor a spell of another type.
#[test]
fn protection_from_spells_of_a_card_type_covers_no_ability_of_such_a_card() {
    let mut game = game();
    let bear = put(&mut game, &PLAIN_CREATURE, 0);
    let lost = put(&mut game, &PLAIN_CREATURE, 0);
    let mut in_zone = |def: &'static CardDef, zone: Zone| {
        let mut obj = Obj::new(game.cards.id_of(def), PlayerId(1), zone);
        obj.timestamp = game.state.timestamp();
        let id = game.state.push_obj(obj);
        game.state.zone_push(zone, id);
        id
    };
    let spell = in_zone(&RED_INSTANT, Zone::STACK);
    let card = in_zone(&RED_INSTANT, Zone::graveyard(PlayerId(1)));
    let creature_spell = in_zone(&PLAIN_CREATURE, Zone::STACK);
    for id in [bear, lost] {
        grant(&mut game, id, EffectKind::ProtectionFromSpellTypes(TypeSet::of(&[CardType::Instant, CardType::Sorcery])));
    }
    grant(&mut game, lost, EffectKind::LoseAllAbilities);
    let cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let q: &dyn Query = &cx;
    let judged = |source: ObjectId| q.chars(bear).protected_from_by(&q.chars(source), || q.mana_value(source), PlayerId(1));
    assert!(judged(spell), "an instant spell");
    let qualities = q.chars(bear).protections_from(&q.chars(spell), q.mana_value(spell), PlayerId(1));
    assert_eq!(qualities, [ProtectionQuality::SpellType(CardType::Instant as u8)], "CR 702.16h: from instant spells, one ability");
    assert!(!judged(card), "an instant card, as the source of its cycling ability");
    assert!(!judged(creature_spell), "a creature spell");
    assert!(q.chars(bear).has_protection() && !q.chars(lost).has_protection(), "CR 613.1f: it goes with every ability");
}

/// Protection from spells and from permanents that were cast this turn (CR 702.16a, Emrakul, the World Anew): of the permanents, only
/// what a spell cast this turn became or, mutating, merged with (CR 702.140f; the owner's ruling, 2026-12-29) is covered - not one cast
/// or mutated on an earlier turn, not one put onto the battlefield, not one a copy, which was not cast, merged with - as is a spell, by
/// the other quality alone. What an effect grants covers the same, and goes with every ability (CR 613.1f).
#[test]
fn protection_from_permanents_cast_this_turn_reads_what_a_spell_of_this_turn_became() {
    fn from_both(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
        chars.protection_spells = true;
        chars.protection_cast_this_turn = true;
    }
    static WARDED: CardDef = CardDef {
        name: "Spell Warded Test Creature",
        statics: &[static_ability(Layer::Ability, itself, from_both, "Protection from spells and from permanents that were cast this turn")],
        ..PLAIN_CREATURE
    };
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&PLAIN_CREATURE, &WARDED])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    game.state.turn.number = 3;
    let warded = put(&mut game, &WARDED, 0);
    let granted = put(&mut game, &PLAIN_CREATURE, 0);
    let lost = put(&mut game, &WARDED, 0);
    for kind in [EffectKind::ProtectionFromSpells, EffectKind::ProtectionFromCastThisTurn] {
        grant(&mut game, granted, kind.clone());
        grant(&mut game, lost, kind);
    }
    grant(&mut game, lost, EffectKind::LoseAllAbilities);
    // One cast this turn, one cast the turn before, one put onto the battlefield, and three that a mutating spell merged with: cast
    // this turn, cast the turn before, and a copy put onto the stack this turn.
    let sources = [0, 1, 2, 3, 4, 5].map(|_| put(&mut game, &PLAIN_CREATURE, 1));
    for (turn, permanent, was_cast, mutating) in
        [(2, sources[1], true, false), (2, sources[4], true, true), (3, sources[0], true, false), (3, sources[3], true, true), (3, sources[5], false, true)]
    {
        let spell = put(&mut game, &PLAIN_CREATURE, 1);
        game.state.update_obj(spell, |o| o.became = Some(permanent));
        let cast = Event::Cast(Cast { spell, player: PlayerId(1), types: TypeSet::of(&[CardType::Creature]), from: ZoneKind::Hand, way: 0, by: Grant::NONE, fact: 0 });
        let mutated = Event::Mutated { permanent, spell, on_top: true };
        for event in [was_cast.then_some(cast), mutating.then_some(mutated)].into_iter().flatten() {
            game.log.push(Record { serial: 0, turn, step: Step::PrecombatMain, active: PlayerId(1), cause: Cause::Turn, event });
        }
    }
    let cx = crate::Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let q: &dyn Query = &cx;
    let judged = |by: ObjectId| sources.map(|source| crate::layers::cast_this_turn_barred(&q.chars(by), q.state(), || q.history(), source));
    let cast_this_turn = [true, false, false, true, false, false];
    assert_eq!(judged(warded), cast_this_turn, "the one cast this turn, and the one a spell cast this turn merged with");
    assert_eq!(judged(granted), cast_this_turn, "granted, it covers the same");
    assert_eq!(judged(lost), [false; 6], "CR 613.1f: the protection is lost with every ability");
    // The other quality covers a spell, which is no permanent, and no permanent.
    let spell = Chars { spell: true, ..q.chars(sources[2]) };
    let from = |by: ObjectId, source: &Chars| q.chars(by).protected_from_by(source, || 0, PlayerId(1));
    assert!(from(warded, &spell) && from(granted, &spell) && !from(lost, &spell), "a spell is covered");
    assert!(!from(warded, &q.chars(sources[0])), "a permanent is none of the spells");
}
