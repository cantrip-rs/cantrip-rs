//! The layer pass (CR 613) on boards the rules and rulings settle: real cards where the engine has them, and test-only
//! ones where it has none (Rune of Flight, the CR 613.9 pair, the loop of KI-61). Each board is put on the battlefield
//! directly, in the timestamp order the case needs.

use std::sync::OnceLock;

use cantrip_engine::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::have_flying;

fn creatures(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Creature)
}

fn lose_flying(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
    c.keywords = Keywords(c.keywords.0 & !Keywords::of(&[Keyword::Flying]).0);
}

/// "Creatures have flying."
static WINGS: CardDef = CardDef {
    name: "Probe Wings",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, creatures, have_flying, "Creatures have flying.")],
    ..CardDef::BLANK
};

/// "Creatures lose flying."
static CLIP: CardDef = CardDef {
    name: "Probe Clip",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, creatures, lose_flying, "Creatures lose flying.")],
    ..CardDef::BLANK
};

/// A creature that prints flying.
static BIRD: CardDef = CardDef {
    name: "Probe Bird",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..CardDef::BLANK
};

fn enchanted(view: &dyn LayerQuery, source: ObjectId, id: ObjectId, _: &Chars) -> bool {
    view.state().obj(source).attached_to == Some(id)
}

fn give_flying_to_equipped(view: &dyn LayerQuery, source: ObjectId, c: &mut Chars) {
    let given = AbilityRef::delayed(view.state().obj(source).card, 0);
    if !c.abilities.contains(&Some(given))
        && let Some(slot) = c.abilities.iter().position(|a| a.is_none())
    {
        c.abilities[slot] = Some(given);
    }
}

/// Rune of Flight's shape (CR 613.7a's example): "Enchanted Equipment has 'Equipped creature has flying.'"
static RUNE: CardDef = CardDef {
    name: "Probe Rune of Flight",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::Ability, enchanted, give_flying_to_equipped, "Enchanted Equipment has \"Equipped creature has flying.\"")],
    delayed: &[granted_static_ability(Layer::Ability, attached_object, have_flying, "Equipped creature has flying.")],
    ..CardDef::BLANK
};

fn lands(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Land)
}

fn add_swamp(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
    c.subtypes = c.subtypes.with(Subtype::Swamp);
}

fn swamps(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Land) && c.has_subtype(Subtype::Swamp)
}

fn plains(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
    c.set_land_subtypes(SubtypeSet::of(&[Subtype::Plains]));
}

/// A Swamp land with "Each land is a Swamp in addition to its other land types."
static BOG: CardDef = CardDef {
    name: "Probe Bog",
    has_cost: false,
    types: TypeSet::of(&[CardType::Land]),
    subtypes: SubtypeSet::of(&[Subtype::Swamp]),
    statics: &[static_ability(Layer::Type, lands, add_swamp, "Each land is a Swamp in addition to its other land types.")],
    ..CardDef::BLANK
};

/// "All Swamps are Plains." (CR 305.7)
static BLEACH: CardDef = CardDef {
    name: "Probe Bleach",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[sets_land_subtypes(swamps, plains, "All Swamps are Plains.")],
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&WINGS, &CLIP, &BIRD, &RUNE, &BOG, &BLEACH])))
}

/// A game with the named cards where named, controlled and owned by the first seat, with the timestamps given.
fn board(cards: &[(&str, Zone, u32)]) -> (Game, Vec<ObjectId>) {
    let filler = table().find("Plains").unwrap();
    let mut game = Game::new(table(), &Setup { decks: vec![vec![filler; 20], vec![filler; 20]], seed: 1, shuffle: false, ..Setup::default() });
    let ids = cards
        .iter()
        .map(|&(name, zone, timestamp)| {
            let mut obj = Obj::new(table().find(name).unwrap_or_else(|| panic!("{name}")), PlayerId(0), zone);
            obj.timestamp = timestamp;
            let id = game.state.push_obj(obj);
            game.state.zone_push(zone, id);
            id
        })
        .collect();
    game.state.see_statics();
    (game, ids)
}

const BF: Zone = Zone::BATTLEFIELD;

/// CR 613.9's example: "has flying" and "loses flying" depend on neither, so the later wins, on a creature that prints flying
/// too.
#[test]
fn has_flying_and_loses_flying_apply_in_timestamp_order() {
    let (game, ids) = board(&[("Probe Wings", BF, 10), ("Probe Clip", BF, 20), ("Probe Bird", BF, 30)]);
    assert!(!game.chars(ids[2]).has(Keyword::Flying), "loses flying, the later");
    let (game, ids) = board(&[("Probe Clip", BF, 10), ("Probe Wings", BF, 20), ("Probe Bird", BF, 30)]);
    assert!(game.chars(ids[2]).has(Keyword::Flying), "has flying, the later");
}

/// Akroma's Memorial and a "loses all abilities" (Turn to Frog's): neither depends on the other, so the later wins.
#[test]
fn akromas_memorial_and_a_loss_of_all_abilities_apply_in_timestamp_order() {
    for (lost_at, flying) in [(20, true), (40, false)] {
        let (mut game, ids) = board(&[("Llanowar Elves", BF, 10), ("Akroma's Memorial", BF, 30)]);
        game.state.effect_push(ContinuousEffect {
            source: ids[0],
            controller: PlayerId(0),
            timestamp: lost_at,
            affected: ids[0],
            kind: EffectKind::LoseAllAbilities,
            duration: Duration::EndOfTurn,
            words: Words::NONE,
        });
        assert_eq!(game.chars(ids[0]).has(Keyword::Flying), flying, "lost at {lost_at}");
    }
}

/// CR 613.7a's example: the ability Rune of Flight gives Colossus Hammer has the later of the two timestamps, and keeps its
/// place after the Hammer's own abilities when the Hammer is attached anew: the equipped creature has flying, and +10/+10.
#[test]
fn rune_of_flight_on_colossus_hammer_gives_flying_whichever_is_newer() {
    for rune_at in [40, 20] {
        let (mut game, ids) = board(&[("Llanowar Elves", BF, 10), ("Colossus Hammer", BF, 30), ("Probe Rune of Flight", BF, rune_at)]);
        game.state.update_obj(ids[1], |o| o.attached_to = Some(ids[0]));
        game.state.update_obj(ids[2], |o| o.attached_to = Some(ids[1]));
        let elves = game.chars(ids[0]);
        assert!(elves.has(Keyword::Flying), "Rune at {rune_at}: flying");
        assert_eq!((elves.power, elves.toughness), (Some(11), Some(11)));
    }
}

/// Humility and Opalescence (the rulings): Opalescence makes Humility a creature in layer 4; their layer-7b parts go on in
/// timestamp order. Humility the earlier: it is a 4/4. Opalescence the earlier: it is a 1/1. Every other creature is 1/1.
#[test]
fn humility_and_opalescence_in_both_orders() {
    let (game, ids) = board(&[("Humility", BF, 10), ("Opalescence", BF, 20), ("Llanowar Elves", BF, 30)]);
    let humility = game.chars(ids[0]);
    assert!(humility.is(CardType::Creature) && (humility.power, humility.toughness) == (Some(4), Some(4)));
    assert_eq!(game.chars(ids[2]).power, Some(1));
    assert!(!game.chars(ids[1]).is(CardType::Creature), "Opalescence animates only other enchantments");
    let (game, ids) = board(&[("Opalescence", BF, 10), ("Humility", BF, 20), ("Llanowar Elves", BF, 30)]);
    let humility = game.chars(ids[1]);
    assert!(humility.is(CardType::Creature) && (humility.power, humility.toughness) == (Some(1), Some(1)));
    assert_eq!(game.chars(ids[2]).power, Some(1));
}

/// Conspiracy and Arcane Adaptation reach creature cards in hand and library (CR 611.3a); neither changes what the other
/// applies to, so timestamp order: Conspiracy first, the card is a Goblin Saproling; Adaptation first, a Goblin alone.
#[test]
fn conspiracy_and_arcane_adaptation_in_hand_and_library_apply_in_timestamp_order() {
    for (conspiracy, adaptation, expected) in [(10, 20, vec![Subtype::Goblin, Subtype::Saproling]), (20, 10, vec![Subtype::Goblin])] {
        let (mut game, ids) = board(&[
            ("Conspiracy", BF, conspiracy),
            ("Arcane Adaptation", BF, adaptation),
            ("Llanowar Elves", Zone::hand(PlayerId(0)), 30),
            ("Llanowar Elves", Zone::library(PlayerId(0)), 31),
        ]);
        // Chosen as each entered, by its own text (CR 607.2d).
        for (id, value) in [(ids[0], Subtype::Goblin), (ids[1], Subtype::Saproling)] {
            let text = game.cards.linked_to(&game.state, id).text;
            let choices = <cantrip_state::Choices as cantrip_state::ChoiceRecord>::entered(text, cantrip_state::Entered { subtype: Some(value), ..Default::default() });
            game.state.update_obj(id, |o| o.marks.choices = choices);
        }
        for &card in &ids[2..] {
            let c = game.chars(card);
            let creature_types: Vec<Subtype> = c.subtypes.iter().filter(|t| t.is_creature_type()).collect();
            assert_eq!(creature_types, expected, "Conspiracy at {conspiracy}");
        }
    }
}

/// CR 702.26b: a phased-out permanent is treated as though it doesn't exist. A Woodland Changeling (a Saproling, no land)
/// on the battlefield makes Blood Moon depend on Life and Limb, and the two loop (timestamp order: Taiga a Saproling
/// creature Mountain); phased out, it is no object either effect could apply to, Blood Moon applies first, and Taiga is a
/// plain Mountain.
#[test]
fn a_phased_out_changeling_is_no_object_the_layers_judge() {
    let taiga = |changeling: Zone| {
        let (game, ids) = board(&[("Life and Limb", BF, 10), ("Taiga", BF, 20), ("Woodland Changeling", changeling, 30), ("Blood Moon", BF, 40)]);
        game.chars(ids[1])
    };
    let looped = taiga(BF);
    assert!(looped.is(CardType::Creature) && looped.has_subtype(Subtype::Saproling) && looped.has_subtype(Subtype::Mountain));
    let plain = taiga(Zone::PHASED_OUT);
    assert_eq!(plain.types, TypeSet::of(&[CardType::Land]));
    assert_eq!(plain.subtypes, SubtypeSet::of(&[Subtype::Mountain]));
}

/// Blood Moon and Urborg, Tomb of Yawgmoth, in either order: Blood Moon takes Urborg's ability (CR 305.7: its existence
/// depends on Blood Moon, CR 613.8a), so no land is a Swamp; Urborg is a Mountain.
#[test]
fn blood_moon_and_urborg_in_either_order_leave_no_swamp() {
    for (urborg, moon) in [(10, 20), (20, 10)] {
        let (game, ids) = board(&[("Urborg, Tomb of Yawgmoth", BF, urborg), ("Blood Moon", BF, moon), ("Plains", BF, 30)]);
        assert_eq!(game.chars(ids[0]).subtypes, SubtypeSet::of(&[Subtype::Mountain]), "Urborg at {urborg}");
        assert_eq!(game.chars(ids[2]).subtypes, SubtypeSet::of(&[Subtype::Plains]), "Urborg at {urborg}");
        assert!(game.lost_all_abilities(ids[0]), "Urborg lost its rules text");
    }
}

/// KI-61's loop: a Swamp land whose own ability makes each land a Swamp, and "All Swamps are Plains" (CR 305.7). Each changes
/// the other's existence or reach (CR 613.8a), so they apply in timestamp order (CR 613.8b). The Bog first: the Mountain
/// becomes a Swamp, then both are Plains. The Bleach first: the Bog is a Plains and loses its ability before it applies, and
/// the Mountain stays a Mountain.
#[test]
fn a_lands_own_ability_and_a_land_type_setter_in_a_loop_apply_in_timestamp_order() {
    let (game, ids) = board(&[("Probe Bog", BF, 10), ("Probe Bleach", BF, 20), ("Mountain", BF, 30)]);
    assert_eq!(game.chars(ids[2]).subtypes, SubtypeSet::of(&[Subtype::Plains]));
    assert_eq!(game.chars(ids[0]).subtypes, SubtypeSet::of(&[Subtype::Plains]));
    let (game, ids) = board(&[("Probe Bleach", BF, 10), ("Probe Bog", BF, 20), ("Mountain", BF, 30)]);
    assert_eq!(game.chars(ids[2]).subtypes, SubtypeSet::of(&[Subtype::Mountain]));
    assert_eq!(game.chars(ids[1]).subtypes, SubtypeSet::of(&[Subtype::Plains]));
    assert!(game.lost_all_abilities(ids[1]), "the Bog lost its rules text");
}

fn plus_its_power(view: &dyn LayerQuery, source: ObjectId, c: &mut Chars) {
    // Its power as the layer stands, read through the view (the contract of `apply`): not from `c`, which it only writes.
    let power = view.chars(source).power.unwrap_or(0);
    c.power = c.power.map(|p| p + power);
}

fn itself(_: &dyn LayerQuery, source: ObjectId, id: ObjectId, _: &Chars) -> bool {
    source == id
}

/// "This creature gets +X/+0, where X is its power."
static DOUBLER: CardDef = CardDef {
    name: "Probe Doubler",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    statics: &[static_ability(Layer::PtModify, itself, plus_its_power, "This creature gets +X/+0, where X is its power.")],
    ..CardDef::BLANK
};

fn other_small_creatures(view: &dyn LayerQuery, holder: ObjectId) -> i32 {
    let you = view.state().obj(holder).controller;
    view.state()
        .battlefield()
        .iter()
        .filter(|&&other| other != holder && view.state().obj(other).controller == you)
        .filter(|&&other| {
            let c = view.chars(other);
            c.is(CardType::Creature) && c.power.is_some_and(|p| p <= 2)
        })
        .count() as i32
}

fn plus_per_small_creature(view: &dyn LayerQuery, holder: ObjectId, c: &mut Chars) {
    let n = other_small_creatures(view, holder);
    c.power = c.power.map(|p| p + n);
}

/// A creature an effect gives "This creature gets +1/+0 for each other creature you control with power 2 or less."
static RALLIER: CardDef = CardDef {
    name: "Probe Rallier",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    delayed: &[granted_static(Layer::PtModify, plus_per_small_creature, "This creature gets +1/+0 for each other creature you control with power 2 or less.")],
    ..CardDef::BLANK
};

fn artifacts(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, c: &Chars) -> bool {
    c.is(CardType::Artifact)
}

fn creature_too(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
    c.types = c.types.with(CardType::Creature);
}

fn plus_per_small_creature_each(view: &dyn LayerQuery, source: ObjectId, id: ObjectId, c: &mut Chars) {
    let you = view.state().obj(source).controller;
    let n = view
        .state()
        .battlefield()
        .iter()
        .filter(|&&other| other != id && other != source && view.state().obj(other).controller == you)
        .filter(|&&other| {
            let o = view.chars(other);
            o.is(CardType::Creature) && !o.is(CardType::Artifact) && o.power.is_some_and(|p| p <= 2)
        })
        .count() as i32;
    c.power = c.power.map(|p| p + n);
}

/// "Each artifact is a creature in addition to its other types and gets +1/+0 for each nonartifact creature you control with
/// power 2 or less": one effect in layers 4 and 7c (CR 613.6), what its later part does decided by other objects.
static FOUNDRY: CardDef = CardDef {
    name: "Probe Foundry",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[
        static_ability(Layer::Type, artifacts, creature_too, "Each artifact is a creature in addition to its other types"),
        static_ability_for_each(Layer::PtModify, artifacts, plus_per_small_creature_each, "and gets +1/+0 for each nonartifact creature you control with power 2 or less.")
            .continues(),
    ],
    ..CardDef::BLANK
};

static TRINKET: CardDef =
    CardDef { name: "Probe Trinket", types: TypeSet::of(&[CardType::Artifact]), power: Some(1), toughness: Some(1), ..CardDef::BLANK };

fn more_table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&BIRD, &DOUBLER, &RALLIER, &FOUNDRY, &TRINKET])))
}

fn board_of(table: &'static CardTable, cards: &[(&str, u32)]) -> (Game, Vec<ObjectId>) {
    let filler = table.find("Plains").unwrap();
    let mut game = Game::new(table, &Setup { decks: vec![vec![filler; 20], vec![filler; 20]], seed: 1, shuffle: false, ..Setup::default() });
    let ids = cards
        .iter()
        .map(|&(name, timestamp)| {
            let mut obj = Obj::new(table.find(name).unwrap_or_else(|| panic!("{name}")), PlayerId(0), BF);
            obj.timestamp = timestamp;
            let id = game.state.push_obj(obj);
            game.state.zone_push(BF, id);
            id
        })
        .collect();
    game.state.see_statics();
    (game, ids)
}

fn pump(game: &mut Game, id: ObjectId, timestamp: u32) {
    game.state.effect_push(ContinuousEffect {
        source: id,
        controller: PlayerId(0),
        timestamp,
        affected: id,
        kind: EffectKind::Pump(2, 2),
        duration: Duration::EndOfTurn,
        words: Words::NONE,
    });
}

/// CR 613.8a, "what it does": "+X/+0 where X is its power", the older, depends on Glorious Anthem, which changes its power,
/// and waits for it: a 2/2 is 3/3 under the Anthem, then +3/+0 - 6/3. (In timestamp order it would be 5/3.)
#[test]
fn an_effect_that_reads_its_own_object_waits_for_what_changes_it() {
    let (game, ids) = board_of(more_table(), &[("Probe Doubler", 10), ("Glorious Anthem", 20)]);
    let c = game.chars(ids[0]);
    assert_eq!((c.power, c.toughness), (Some(6), Some(3)));
}

/// A granted static ability (CR 613.1f) whose effect another 7c effect decides: the pump makes the other creature too big to
/// count, so the older ability depends on it and waits (CR 613.8a): +0, not +1.
#[test]
fn a_granted_static_ability_depends_through_what_it_does() {
    let (mut game, ids) = board_of(more_table(), &[("Probe Rallier", 10), ("Probe Bird", 11)]);
    let rallier = game.state.obj(ids[0]).card;
    game.state.effect_push(ContinuousEffect {
        source: ids[0],
        controller: PlayerId(0),
        timestamp: 12,
        affected: ids[0],
        kind: EffectKind::AddAbility(AbilityRef::delayed(rallier, 0)),
        duration: Duration::EndOfTurn,
        words: Words::NONE,
    });
    assert_eq!(game.chars(ids[0]).power, Some(2), "+1/+0 for the Bird");
    pump(&mut game, ids[1], 30);
    assert_eq!(game.chars(ids[0]).power, Some(1), "the pumped Bird no longer counts");
}

/// CR 613.6 with 613.8a: the 7c part of an effect begun in layer 4 applies to the set its first part did, and what it does
/// still depends on another 7c effect - the pump that makes the Bird too big to count - and waits for it.
#[test]
fn a_continued_part_depends_through_what_it_does() {
    let (mut game, ids) = board_of(more_table(), &[("Probe Foundry", 10), ("Probe Trinket", 11), ("Probe Bird", 12)]);
    assert_eq!(game.chars(ids[1]).power, Some(2), "+1/+0 for the Bird");
    pump(&mut game, ids[2], 30);
    assert_eq!(game.chars(ids[1]).power, Some(1), "the pumped Bird no longer counts");
}

/// The static abilities whose effect changes nothing on any object or raw state the check tries, each with why.
const INERT: &[(&str, &str)] = &[
    (
        "Rabid Wombat",
        "its effect counts Auras attached to it, and the synthetic boards hold no attachments; its scenarios show two controllers' Auras, removal of an Aura, an Equipment on it and an Aura on another creature",
    ),
    (
        "Mirror Golem",
        "its effect gives protection from the card types of the card exiled with it, a link no synthetic state makes; its scenarios show both types of an exiled artifact creature, an exiled instant, and none with nothing exiled",
    ),
    (
        "Academy Instructor",
        "its effect counts Officer tokens its controller controls, and the synthetic boards hold none; a scenario of the card shows the +1/+0 for itself as an Officer token",
    ),
    (
        "Anya, Merciless Angel",
        "its effect counts the opponents whose life total is less than half their starting life total, and the synthetic boards sit at starting life; its scenarios show +3/+3 for each opponent at 8 life, none at exactly half, and indestructible while one is below half",
    ),
    (
        "Bloodbraid Marauder",
        "its effect gives cascade while four or more card types are among cards in its controller's graveyard, and the synthetic graveyards hold only creature cards; its scenarios show cascade with four types and none with three",
    ),
    (
        "Colossal Rattlewurm",
        "its effect gives it flash while its controller controls a Desert, and the synthetic boards hold none; its scenarios show flash with a Desert, on the stack and on the battlefield, and none without one",
    ),
    (
        "Crashing Tide",
        "its effect gives it flash on the stack while its controller controls a Merfolk, and the synthetic boards hold none; its scenarios show what looks for a spell with flash finding it with a Merfolk",
    ),
    (
        "Take for a Ride",
        "its effect gives it flash on the stack while its controller has committed a crime this turn, and the synthetic histories hold none; its scenarios show what looks for a spell with flash finding it after a crime and not before",
    ),
    (
        "Clara Oswald",
        "its effect gives the color chosen for a commander before the game begins, and no synthetic object is a commander; its scenarios show that color on the battlefield and in the hand, and none for a copy of her",
    ),
    (
        "Meatsqueak, Hoard Lord",
        "its effect counts every full seven Foods its controller controls, and the synthetic boards hold no Food; its scenarios show nothing for six Foods, +3/+3 for seven and +6/+6 for fourteen",
    ),
    (
        "Grand Nagus Zek",
        "its effect counts Treasures its controller controls, and the synthetic boards hold none; a scenario of the card shows the +1/+1 for each",
    ),
    (
        "Agatha's Soul Cauldron",
        "its effect gives the abilities of the creature cards exiled with it (`Obj::exiled`), a link no synthetic state makes; it reads them through the view and writes abilities only",
    ),
    (
        "Evershrike",
        "its effect counts the Auras attached to it, and the synthetic boards hold no attachments; its scenario shows Pacifism attached to it and +2/+2 for that one Aura",
    ),
    (
        "Sharkey, Tyrant of the Shire",
        "its effect gives the activated abilities, mana abilities apart, of lands an opponent of its controller controls, and the synthetic boards hold no such land; its scenario shows Castle Ardenvale's ability on it, and neither that land's mana ability nor its controller's own land's; it reads them through the view and writes abilities only",
    ),
    (
        "Manascape Refractor",
        "its effect gives the activated abilities of every land on the battlefield, and the synthetic boards hold no land there beside the object asked about; its scenarios show the abilities of a Forest, a Strip Mine and a Shivan Gorge, those of both players' lands, and none with no land left; it reads them through the view and writes abilities only",
    ),
    (
        "Territory Forge",
        "its effect gives the activated abilities of the artifact or land card exiled with it, and the mana ability a basic land's subtype implies (CR 305.6), a link no synthetic state makes; it reads them through the view and writes abilities only",
    ),
    (
        "Drach'Nyen",
        "its bonus is the power of the card exiled with it, a link no synthetic state makes; its scenarios show an exiled card's power, a power defined in exile, and only menace with nothing exiled",
    ),
    (
        "Psychic Paper",
        "its effect gives the name and creature type chosen as it became attached, choices no synthetic state holds; its scenarios show both on the creature, and chosen again for another",
    ),
    (
        "Vile Manifestation",
        "its effect counts the cards with cycling in its controller's graveyard, and the synthetic graveyards hold only Llanowar Elves and Lightning Bolt; its scenarios show +1/+0 for each cycling and typecycling card, and nothing for other cards or an opponent's",
    ),
    (
        "Commander's Insignia",
        "its effect counts the times its controller has cast their commander from the command zone, and no commander was cast in the synthetic games; its scenarios show +1/+1 for each cast, both partners' among them, and nothing for a cast from hand",
    ),
    (
        "Graceblade Artisan",
        "its effect counts Auras attached to it, and the synthetic boards hold no attachments; its scenarios show +2/+2 for an Aura on it, and nothing for an Aura on another creature of its controller",
    ),
    (
        "Gleam of Authority",
        "its effect counts the +1/+1 counters on its controller's other creatures, and the synthetic boards put no counters on any object; its scenarios show the count, the enchanted creature's own counters and a noncreature's left out, and the enchanted creature of an opponent",
    ),
    (
        "Locus of Enlightenment",
        "its effect gives the activated abilities of the cards used to craft it, a link no synthetic state makes; it writes abilities only",
    ),
    (
        "Tomik, Orzhov Lawmage",
        "the ability it grants is a rule of the declaration of attackers (`CardDef::attack_limits`, CR 508.1c) that the core asks of Tomik; the granted ability's effect changes no characteristic",
    ),
    (
        "Duplicant",
        "it reads the creature card exiled with it, through the link to the exiled card (`Obj::exiled`), which no synthetic state makes; its scenarios show the power, toughness and creature types of the exiled card, of the later of two, and its own again once that card has left exile",
    ),
    (
        "Death-Mask Duplicant",
        "its effect gives the abilities of the cards exiled with it, a link no synthetic state makes; its scenarios show flying, first strike, double strike, haste, trample, fear, landwalk and protection of exiled cards",
    ),
    (
        "Escaped Shapeshifter",
        "its effect copies flying, first strike, trample and protection from colors from the creatures of its controller's opponents, and the synthetic boards hold none that has them; its scenarios show each of the four shared, none from a creature of its controller, and none from another Escaped Shapeshifter",
    ),
    (
        "Wretched Bonemass",
        "its effect gives the keywords of the cards used to craft it, read through the view (`LayerQuery::chars`), a link no synthetic state makes",
    ),
    (
        "The Third Doctor",
        "its effect counts noncreature tokens its controller controls, and the synthetic boards hold none; its scenarios show the +1/+1 for each such token, and none for a creature token or an opponent's token",
    ),
    (
        "Strata Scythe",
        "its effect counts the lands with the name of the card exiled with it, a link no synthetic state makes; its scenarios show +1/+1 for each such land of every player",
    ),
    (
        "Dark Impostor",
        "its effect gives the activated abilities of the creature cards exiled with it, a link no synthetic state makes; its scenarios show the mana ability of an exiled Elf being activated by the Impostor",
    ),
    (
        "Knight of the Reliquary",
        "its effect counts the land cards in its controller's graveyard, and the synthetic graveyards hold only creature cards; a scenario of the card shows the +1/+1 for each",
    ),
    (
        "Soulflayer",
        "its effect gives the listed keywords of the creature cards its delve exiled, a link no synthetic state makes; its scenarios show the keywords of one and of several exiled cards, a card that leaves exile, and none for a noncreature card or a permanent that was not cast",
    ),
    (
        "Rayami, First of the Fallen",
        "its effect gives the listed keywords of the exiled creature cards with a blood counter, and no synthetic card has one; its scenarios show the keywords of several exiled cards, and none from a card without a counter or a Vehicle card",
    ),
    (
        "Takeno, Samurai General",
        "its effect counts the bushido of the creature it applies to, and no creature the check tries has any; its scenarios show +2/+2 for a Samurai with bushido 2 and +1/+1 for one with bushido 1",
    ),
    (
        "Primal Whisperer",
        "its effect counts the face-down creatures on the battlefield, and the synthetic boards hold none; its scenarios show +2/+2 for each, those of both players, and the bonus added to a base size another effect set",
    ),
    (
        "Samut, the Driving Force",
        "its effect adds its controller's speed to the power, and the synthetic players have none (speed starts when a player's engine starts); its scenarios show the +X/+0 at speed 1 and 2 for its controller and for the opponent when Samut is theirs",
    ),
    (
        "Haktos the Unscarred",
        "its effect reads the number chosen at random as it entered, a choice no synthetic state holds; its scenarios show protection from every mana value but the chosen one, and a copy with a number of its own",
    ),
    (
        "Diligent Farmhand",
        "its ability changes no characteristic: Muscle Burst asks for it as it counts the graveyards; its scenarios show the count with it in either player's graveyard, and without its abilities",
    ),
    (
        "Myr Welder",
        "its effect grants the activated abilities of the cards exiled with it, a link no synthetic state makes; its scenarios show the abilities of one and of several exiled artifacts",
    ),
    (
        "Mairsil, the Pretender",
        "its effect grants the activated abilities of the exiled cards its controller owns with cage counters on them, and no synthetic board puts a cage counter on a card; its scenarios show the abilities of caged cards, none for a card without a cage counter or while another player controls it, and the limit of one activation each turn",
    ),
    (
        "Steward of the Harvest",
        "its effect grants the activated abilities of the land cards exiled with it, a link no synthetic state makes; its scenarios show a Forest's, a Strip Mine's and a Mountain's",
    ),
    (
        "Rex, Cyber-Hound",
        "its effect grants the activated abilities of the cards in exile with a brain counter, and the synthetic boards hold no such card; a scenario shows Rex use the activated ability of a creature card it exiled from a graveyard",
    ),
    (
        "Kelsien, the Plague",
        "its effect counts the experience counters its controller has, and the synthetic players have none; its scenarios show +1/+1 for each experience counter from a ping that kills, and none from a ping that does not kill",
    ),
    (
        "Idris, Soul of the TARDIS",
        "its +X/+X reads the mana value of the card exiled with it and it grants that card's abilities, both through the link to the exiled card (`Obj::exiled`), which no synthetic state makes; its scenarios show 4/4 while Sol Ring is exiled, the mana ability of an exiled Sol Ring, the triggered ability of an exiled Dragon's Claw, and 6/6 with the abilities of both cards when two are exiled",
    ),
    (
        "Evin, Waterdeep Opportunist",
        "its effect counts the Treasures its controller controls, and the synthetic boards hold none; its scenarios show the +2/+0 for each, with one and with two of them",
    ),
    (
        "Filigree Racer (Jump-start)",
        "the jump-start it gives a card changes no characteristic: the cast it allows looks for it on the card; its scenarios show the cast, the discard, the exile after, and none once the turn has ended",
    ),
    (
        "Vanguard of the Restless",
        "its effect counts the times its controller has cast their commander from the command zone, and the synthetic boards have no commander; its scenarios show +1/+1 for each of two casts, for Spirits its controller controls only",
    ),
    (
        "Outcaster Greenblade",
        "its effect counts the Deserts its controller controls, and the synthetic boards hold none; its scenarios show +1/+1 for a Desert it controls, and none for an opponent's Desert or a land that is no Desert",
    ),
    (
        "Mycosynth Fiend",
        "its effect adds the poison counters its controller's opponents have, and no synthetic player has any; its scenario shows +1/+1 for each counter of two opponents together and none for its controller's own",
    ),
    (
        "Tempest Djinn",
        "its effect counts the basic Islands its controller controls, and the synthetic boards hold none; its scenario shows +1/+0 for each basic Island, and none for an opponent's Island or a nonbasic one",
    ),
    (
        "Confession Dial (Escape)",
        "the escape it gives a card changes no characteristic: the cast it allows looks for it on the card; its scenarios show that cast and its cost of three exiled cards",
    ),
    (
        "Ellywick Tumblestrum emblem",
        "its +2/+2 counts the differently named dungeons its controller has completed, and the synthetic boards have no history of any; its scenarios show +0/+0 with none, +2/+2 with one, and +4/+4 with one completed twice and another once",
    ),
    (
        "Skill Borrower",
        "its effect copies the activated abilities of the artifact or creature card on top of its controller's library, and the synthetic libraries hold no such card with an activated ability; its scenarios show the mana ability of a creature and of an artifact on top, the ability of the top card of its controller's library when its owner is another player, and none for a land on top",
    ),
    (
        "Elturel Survivors",
        "its effect counts the lands of the player it is attacking, and no synthetic object is attacking; its scenario shows +2/+0 against a player with two lands, +1/+0 for the myriad token against one with one, and nothing once combat is over",
    ),
    (
        "Conspicuous Snoop",
        "its effect copies the activated abilities of the Goblin card on top of its controller's library, and the synthetic libraries hold no such card with an activated ability; its scenarios show a Goblin creature's and a changeling artifact's abilities, the abilities of the new controller's top card, none of the opponent's and none of a card that is no Goblin",
    ),
    (
        "Marvin, Murderous Mimic",
        "its effect copies the activated abilities of the other creatures its controller controls, and the synthetic boards hold no creature with an activated ability; its scenarios show the abilities of its controller's creatures (a granted one too), none of an opponent's, and none from a creature with its own name",
    ),
    (
        "Phyrexian Ingester",
        "its effect adds the power and toughness of the creature card exiled with it, a link no synthetic state makes; its scenarios show a Tarmogoyf's changing with the graveyards, and nothing for a card that is no creature card",
    ),
    (
        "Drana and Linvala",
        "its effect copies the activated abilities of the creatures its controller's opponents control, and the synthetic boards hold no creature with an activated ability; its scenarios show the lent ability of an opposing creature, none of its controller's own creatures and none of an opposing noncreature artifact",
    ),
    (
        "Serra's Emissary",
        "its effect gives protection from the card type chosen as it entered (`choose::chosen_card_type_in_layers`), a choice no synthetic state holds; its scenarios show the Emissary and another creature of its controller refused as the target of a spell of the type chosen, and a creature of the opponent and a noncreature permanent of its controller not",
    ),
    (
        "Lavabrink Venturer",
        "its effect reads odd or even, chosen as it entered, a choice no synthetic state holds; its scenarios show protection from mana values of the chosen quality, zero among the even ones, and a copy with a choice of its own",
    ),
    (
        "Koh, the Face Stealer",
        "its effect grants the activated and triggered abilities of the last card chosen among those exiled with it, a chosen-object record and exile links no synthetic state holds; its scenarios show the tap ability and tapped trigger of the chosen card, a granted linked pair kept apart from Koh's own, the replacement by a later choice, and the loss when the card leaves exile",
    ),
    (
        "Thorin, King of Durin's Folk",
        "its effect counts artifact tokens its controller controls, and the synthetic boards hold none; its scenarios show the +1/+0 for each Treasure on another Dwarf, and none for a nontoken artifact",
    ),
    (
        "Hazel's Brewmaster",
        "its effect gives the activated abilities of the creature cards exiled with it, a link no synthetic state makes; it reads them through the view and writes abilities only",
    ),
    (
        "Hold the Gates",
        "its toughness effect counts the Gates its controller controls, and the synthetic boards hold none; its scenarios show +0/+1 for each Gate it controls, none for an opponent's, and vigilance with no Gate",
    ),
    (
        "Glaive of the Guildpact",
        "its power effect counts the Gates its controller controls, and the synthetic boards hold none; its scenarios show +1/+0 for each Gate its controller controls and none for an opponent's, and vigilance and menace on the equipped creature",
    ),
    (
        "Gatherer of Graces",
        "its effect counts the Auras attached to it, whoever controls them, and the synthetic boards hold no attachments; its scenarios show +1/+1 for each Aura attached to it and the loss of one when an Aura is sacrificed",
    ),
    (
        "Kor Spiritdancer",
        "its effect counts the Auras attached to it, and the synthetic boards hold no attachments; its scenario shows +2/+2 for the one Aura attached to it and nothing for an Aura on another creature",
    ),
    (
        "Aura Gnarlid",
        "its effect counts the Auras on the battlefield, and the synthetic boards hold none; its scenarios show +1/+1 for a Pacifism on the battlefield, and that a blocker of smaller power cannot block it",
    ),
    (
        "Knowledge Is Power",
        "its effect counts the cards its controller has drawn this turn, and the synthetic histories hold no draw; its scenarios show +X/+X for its controller's draws, none of the opponent's, and nothing again on the next turn",
    ),
    (
        "Herald of Leshrac",
        "its effect counts the lands its controller controls but does not own, and on the synthetic boards everyone owns what they control; its scenarios show +1/+1 for each land it took, and none for a land its controller owns",
    ),
    (
        "Crusading Knight",
        "its power and toughness effect counts the Swamps its controller's opponents control, and the synthetic boards hold none; its scenarios show +1/+1 for each Swamp of the opponent, and none for a Swamp of its controller",
    ),
    (
        "Lashwrithe",
        "its effect counts the Swamps its controller controls, and the synthetic boards hold none; its scenario shows +1/+1 for each Swamp, basic or not, none for an opponent's, and the land type its text is changed to",
    ),
    (
        "Ravager's Mace",
        "its power effect counts the party of its controller, and the synthetic boards hold no Cleric, Rogue, Warrior or Wizard; its scenarios show +1/+0 for each creature in the party",
    ),
    (
        "Jubilant Skybonder (Spells your opponents cast",
        "the ability it gives is only a mark that its cost change looks for, so its own effect writes nothing on any object; its scenarios show the {2} more for each creature with it that an opponent's spell targets, and none for a creature without flying",
    ),
    (
        "Crown of Skemfar",
        "its effect counts the Elves its controller controls, and the synthetic boards hold none; its scenario shows +1/+1 for each Elf it controls, as one more arrives, and none for an opponent's Elf",
    ),
    (
        "Armored Ascension (Enchanted creature gets +1/+1 for each Plains you control",
        "its power and toughness effect counts the Plains its controller controls, and the synthetic boards hold none; its scenario shows +1/+1 for each Plains of the Aura's controller on an opponent's creature, and none for that opponent's Plains",
    ),
    (
        "Marauding Knight",
        "its power and toughness effect counts the Plains its controller's opponents control, and the synthetic boards hold none; its scenarios show +1/+1 for each Plains of the opponent, and none for a Plains of its controller",
    ),
    (
        "Helm of the Gods",
        "its effect counts the enchantments its controller controls, and the synthetic boards hold none; its scenario shows none, one and two Alms counted for the creature the Helm is on, and an opponent's Alms not counted",
    ),
    (
        "Callaphe, Beloved of the Sea (Spells your opponents cast",
        "the ability it gives is only a mark that its cost change looks for, so its own effect writes nothing on any object; its scenarios show the {1} more for each permanent with it that an opponent's spell targets, and none once the permanent has lost it",
    ),
    (
        "Commander's Plate",
        "its protection effect reads its controller's commanders' color identity, and no synthetic object is a commander; its scenarios show the colors outside a white commander's identity and two partners', and none with no commander",
    ),
    (
        "Tangleweave Armor",
        "its effect reads the mana values of its controller's commanders, and no synthetic object is a commander; its scenarios show the greatest among them in any zone, none of an opponent's, not a phased-out one, and +0/+0 with none",
    ),
    (
        "Kalemne, Disciple of Iroas",
        "its effect counts the experience counters its controller has, and the synthetic boards give no player any; its scenarios show a counter for a five-drop, none for a four-drop, and none for an opponent's five-drop",
    ),
    (
        "Rolling Hamsphere",
        "its effect counts the Hamsters its controller controls, and the synthetic boards hold none; its scenario shows +1/+1 for each of six Hamsters",
    ),
    (
        "Crash of Rhino Beetles",
        "its effect gives +10/+10 while its controller controls ten or more lands, and the synthetic boards hold fewer; its scenarios show 5/5 with nine lands, 15/15 with ten, and trample over a blocking Ornithopter",
    ),
    (
        "Vishgraz, the Doomhive",
        "its effect adds the poison counters its controller's opponents have, and no synthetic player has any; its scenarios show +1/+1 for each counter of two opponents together and none for its controller's own",
    ),
    (
        "Cairn Wanderer",
        "its effect gives the listed keywords of the creature cards in every graveyard, and no creature card in the synthetic graveyards has one of them; its scenarios show the keywords of cards in an opponent's graveyard, haste lost with the card that had it, and nothing from a Vehicle card",
    ),
    (
        "Umbris, Fear Manifest",
        "its effect counts the cards its controller's opponents own in exile, and the synthetic boards hold none; its scenarios show +1/+1 for each card there",
    ),
    (
        "Yavimaya Enchantress",
        "its effect counts the enchantments on the battlefield, and the synthetic boards hold none; its scenarios show +1/+1 for a Pacifism on the battlefield, and 2/2 with no enchantment on the battlefield",
    ),
    (
        "Rampant Frogantua",
        "its effect counts the players who have lost the game, and the synthetic boards hold none; its scenario shows 13/13 once one of three players has conceded",
    ),
    (
        "Heroes' Podium",
        "its effect counts the other legendary creatures its controller controls, and the synthetic boards hold none; its scenario shows nothing for one legendary creature alone and +1/+1 each for two",
    ),
    (
        "Greven, Predator Captain",
        "its effect counts the life its controller has lost this turn, and no synthetic player has lost any; a scenario of the card shows +3/+0 for 3 life lost, 1 life gained not taken off, and the bonus gone the next turn",
    ),
    (
        "Dollhouse of Horrors (copy exception)",
        "its effect counts the Constructs its controller controls, and the synthetic boards hold none; its scenarios show +1/+1 for the token itself, one more for another Construct, and 3/3 each for the token and its copy",
    ),
    (
        "Tuvasa the Sunlit",
        "its effect counts the enchantments its controller controls, and the synthetic boards hold none; its scenario shows +1/+1 for each enchantment it controls",
    ),
    (
        "Omnath, Locus of the Void",
        "its effect counts the unspent mana of its controller, and no synthetic player has any; its scenario shows +1/+1 for each, restricted mana included, as it is added and kept",
    ),
    (
        "Omnath, Locus of Mana",
        "its effect counts its controller's unspent green mana, and no synthetic player has any; its scenarios show +1/+1 for each, restricted mana included",
    ),
    (
        "Minthara, Merciless Soul",
        "its effect counts its controller's experience counters, and no synthetic player has any; its scenario shows +1/+0 for each",
    ),
    (
        "Bruenor Battlehammer",
        "its power effect counts the Equipment attached to each creature, and the synthetic boards hold no attachments; its scenario shows +2/+0 for each Equipment on two creatures and nothing for a creature without one",
    ),
    (
        "Gornog, the Red Reaper",
        "its power effect counts the Cowards its controller's opponents control, and the synthetic boards hold none; its scenarios show +1/+0 for one Coward, +2/+0 for two once its text names Elf, and nothing on a creature that is no Warrior",
    ),
    (
        "Greymond, Avacyn's Stalwart (Humans you control have each",
        "its effect gives the pair its controller chose as it entered, and no synthetic object holds a chosen option; its scenarios show each of the three pairs",
    ),
];

/// The contract of every static ability's effect (`StaticApply`), across the whole card table: applied to synthetic objects
/// that differ in one field, each effect does what one instruction does to any object - it takes no value from the
/// object it is given. The corpus checks the effects it reaches under `CANTRIP_VERIFY`; this checks every one.
#[test]
fn no_static_ability_takes_a_value_from_its_object() {
    let found = apply_contract_check(more_table());
    assert!(found.breaches.is_empty(), "{}", found.breaches.join("\n"));
    let untested: Vec<&str> =
        found.inert.iter().map(|s| s.as_str()).filter(|line| !INERT.iter().any(|(name, _)| line.starts_with(name))).collect();
    assert!(untested.is_empty(), "changed nothing anywhere it was tried, so untested:\n{}", untested.join("\n"));
}

// The contract checker must exercise a typed pair and still detect an effect that illegally reads the affected object.
fn bad_with_chosen_pair(q: &dyn LayerQuery, source: ObjectId, c: &mut Chars) {
    if q.state().chosen_subtype_pair(q.linked_to(source)).is_some() {
        c.power = c.power.map(|p| p + p);
    }
}
static BAD_CHOSEN_PAIR: CardDef = CardDef {
    name: "Probe Bad Chosen Pair",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::PtModify, creatures, bad_with_chosen_pair, "Uses the chosen pair and doubles power.")],
    ..CardDef::BLANK
};

#[test]
fn chosen_pair_contract_scene_exercises_real_effect_and_detects_bad_object_read() {
    let (mut game, ids) = board(&[("Illusionary Terrain", BF, 1), ("Forest", BF, 2)]);
    let text = game.cards.linked_card(game.state.obj(ids[0]).card);
    let choices = <cantrip_state::Choices as cantrip_state::ChoiceRecord>::entered(text, cantrip_state::Entered {
        subtype_pair: Some([Subtype::Forest, Subtype::Island]), ..Default::default()
    });
    game.state.update_obj(ids[0], |o| o.marks.choices = choices);
    assert!(game.chars(ids[1]).has_subtype(Subtype::Island), "the chosen-pair effect actually changes a Forest");
    let names = ["Illusionary Terrain", "Grizzly Bears", "Llanowar Elves", "Taiga", "Forest", "Sol Ring", "Mox Ruby"];
    let table = Box::leak(Box::new(CardTable::new(cantrip_cards::all().into_iter()
        .filter(|card| names.contains(&card.name)).chain([&BAD_CHOSEN_PAIR]))));
    let found = apply_contract_check(table);
    assert!(!found.inert.iter().any(|s| s.starts_with("Illusionary Terrain (")), "{}", found.inert.join("\n"));
    assert!(found.breaches.iter().any(|s| s.starts_with("Probe Bad Chosen Pair (")), "{}", found.breaches.join("\n"));
}

fn plus_its_power_from_chars(_: &dyn LayerQuery, _: ObjectId, c: &mut Chars) {
    // Against the contract: its power read from the object it is given.
    c.power = c.power.map(|p| p + p);
}

/// "+X/+0, where X is its power", its power read from the object it is given: the check finds it.
static BAD_DOUBLER: CardDef = CardDef {
    name: "Probe Bad Doubler",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    statics: &[static_ability(Layer::PtModify, itself, plus_its_power_from_chars, "This creature gets +X/+0, where X is its power.")],
    ..CardDef::BLANK
};

#[test]
fn a_static_ability_that_takes_a_value_from_its_object_is_found() {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    let table = TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&BAD_DOUBLER])));
    let breaches = apply_contract_check(table).breaches;
    assert_eq!(breaches.len(), 1, "{}", breaches.join("\n"));
    assert!(breaches[0].starts_with("Probe Bad Doubler"));
}

fn creature_an_opponent_stores(q: &dyn LayerQuery, source: ObjectId, id: ObjectId, c: &Chars) -> bool {
    // Against the contract of a control-changing reach: the stored controllers, not `LayerQuery::controller`.
    c.is(CardType::Creature) && q.state().obj(id).controller != q.state().obj(source).controller
}

/// "You control each creature an opponent controls", control read from the state: the check finds it.
static BAD_USURPER: CardDef = CardDef {
    name: "Probe Bad Usurper",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[control_changing(creature_an_opponent_stores, "You control each creature an opponent controls.")],
    ..CardDef::BLANK
};

#[test]
fn a_control_changing_reach_that_reads_the_stored_controller_is_found() {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    let table = TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&BAD_USURPER])));
    let breaches = apply_contract_check(table).breaches;
    assert_eq!(breaches.len(), 1, "{}", breaches.join("
"));
    assert!(breaches[0].starts_with("Probe Bad Usurper"));
}

fn creature_while_you_store_another(q: &dyn LayerQuery, source: ObjectId, id: ObjectId, c: &Chars) -> bool {
    // Against the contract: "as long as you control another permanent", that permanent's control read from the state.
    let you = q.controller(source);
    c.is(CardType::Creature)
        && q.state().zone(Zone::BATTLEFIELD).iter().any(|&o| o != source && o != id && q.state().obj(o).controller == you)
}

/// "As long as you control another permanent, you control each creature", a third permanent's control read from the
/// state: the check flips every permanent of its scene, so it finds it.
static BAD_KEEPER: CardDef = CardDef {
    name: "Probe Bad Keeper",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[control_changing(
        creature_while_you_store_another,
        "As long as you control another permanent, you control each creature.",
    )],
    ..CardDef::BLANK
};

#[test]
fn a_control_changing_reach_that_reads_a_third_permanents_stored_controller_is_found() {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    let table = TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&BAD_KEEPER])));
    let breaches = apply_contract_check(table).breaches;
    assert_eq!(breaches.len(), 1, "{}", breaches.join("\n"));
    assert!(breaches[0].starts_with("Probe Bad Keeper"));
}

/// These probes model an Aura whose value depends on its controller's Forests, so its target and the lands must coexist.
fn controlled_forests(q: &dyn LayerQuery, source: ObjectId) -> usize {
    q.state().battlefield().iter().filter(|&&id| q.controller(id) == q.controller(source) && q.chars(id).has_subtype(Subtype::Forest)).count()
}
fn forest_bonus(q: &dyn LayerQuery, source: ObjectId, c: &mut Chars) {
    let n = controlled_forests(q, source) as i32;
    c.power = c.power.map(|p| p.saturating_add(n / 2));
    c.toughness = c.toughness.map(|t| t.saturating_add((n + 1) / 2));
}
fn bad_forest_bonus(q: &dyn LayerQuery, source: ObjectId, c: &mut Chars) {
    if controlled_forests(q, source) >= 2 {
        c.power = c.power.map(|p| p.saturating_add(p));
    }
}
static FOREST_AURA: CardDef = CardDef {
    name: "Probe Forest Aura",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::PtModify, attached_object, forest_bonus, "Enchanted creature gets a bonus for Forests.")],
    ..CardDef::BLANK
};
static BAD_FOREST_AURA: CardDef = CardDef {
    name: "Probe Bad Forest Aura",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::PtModify, attached_object, bad_forest_bonus, "Enchanted creature doubles its power with two Forests.")],
    ..CardDef::BLANK
};

#[test]
fn forest_dependent_aura_is_exercised_and_illegal_object_dependent_effect_is_detected() {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    let table = TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&FOREST_AURA, &BAD_FOREST_AURA])));
    let found = apply_contract_check(table);
    assert!(!found.inert.iter().any(|s| s.starts_with("Probe Forest Aura")), "{}", found.inert.join("\n"));
    assert!(found.breaches.iter().any(|s| s.starts_with("Probe Bad Forest Aura")), "{}", found.breaches.join("\n"));
}

/// Snow-dependent Auras need a creature and a controlled snow land in the same synthetic position.
fn controlled_snow_lands(q: &dyn LayerQuery, source: ObjectId) -> usize {
    q.state().battlefield().iter().filter(|&&id| {
        let c = q.chars(id);
        q.controller(id) == q.controller(source) && c.supertypes.snow && c.is(CardType::Land)
    }).count()
}
fn snow_land_bonus(q: &dyn LayerQuery, source: ObjectId, c: &mut Chars) {
    let count = controlled_snow_lands(q, source) as i32;
    c.power = c.power.map(|p| p.saturating_add(count));
}
fn bad_snow_land_bonus(q: &dyn LayerQuery, source: ObjectId, c: &mut Chars) {
    if controlled_snow_lands(q, source) > 0 {
        c.power = c.power.map(|p| p.saturating_add(p));
    }
}
static SNOW_LAND_AURA: CardDef = CardDef {
    name: "Probe Snow Land Aura",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::PtModify, attached_object, snow_land_bonus, "Enchanted creature gets a bonus for snow lands.")],
    ..CardDef::BLANK
};
static BAD_SNOW_LAND_AURA: CardDef = CardDef {
    name: "Probe Bad Snow Land Aura",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[static_ability(Layer::PtModify, attached_object, bad_snow_land_bonus, "Enchanted creature doubles its power with a snow land.")],
    ..CardDef::BLANK
};

#[test]
fn snow_land_dependent_aura_is_exercised_and_illegal_object_dependent_effect_is_detected() {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    let table = TABLE.get_or_init(|| CardTable::new(cantrip_cards::all().into_iter().chain([&SNOW_LAND_AURA, &BAD_SNOW_LAND_AURA])));
    let found = apply_contract_check(table);
    assert!(!found.inert.iter().any(|s| s.starts_with("Probe Snow Land Aura")), "{}", found.inert.join("\n"));
    assert!(found.breaches.iter().any(|s| s.starts_with("Probe Bad Snow Land Aura")), "{}", found.breaches.join("\n"));
}
