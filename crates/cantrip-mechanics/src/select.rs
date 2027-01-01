//! Ready-made selection rules: what a card's choice of cards or library search may take, written as its Oracle text words
//! it (docs/engine-design.md, "Selection rules"; `cantrip_api::select` is the machinery). **A new card looks here first.**
//! A rule is a `Selection`: a `Count`, the noun its caption uses, and any number of parts, each a plain function the core
//! runs over the cards chosen so far, both to check the answer and to tell the player, as they pick, which cards may be
//! added. It is asked with `choose::select` (a choice among cards) or `library::search` and the `library::find_to_*`
//! wrappers (a library search).
//!
//! What is here:
//!
//! - **Whole rules for the common wordings:** [`CARD`] ("search your library for a card"), [`BASIC_LAND_CARD`],
//!   [`LAND_CARD`], [`CREATURE_CARD`], [`ARTIFACT_CARD`], [`NONLAND_CARD`], and the same nouns for any count: [`cards`],
//!   [`basic_land_cards`], [`land_cards`], [`creature_cards`], [`artifact_cards`]
//!   (`select::basic_land_cards(up_to(2))`).
//! - **Counts:** [`exactly`], [`up_to`], [`ANY_NUMBER`], [`as_many_as_can`] - "a card" of a search with no quality it could
//!   fail to find is `as_many_as_can(1)`; "a [quality] card" may be left unfound (CR 701.23b), `up_to(1)`.
//! - **Qualities of each card:** [`BASIC_LAND`], [`LAND`], [`CREATURE`], [`ARTIFACT`], [`NONLAND`], [`PERMANENT_CARD`], [`mana_value_at_most`], [`mana_value_exactly`],
//!   [`named`].
//! - **Rules of the cards together:** [`DIFFERENT_NAMES`] (CR 201.2b), [`DIFFERENT_MANA_VALUES`] (CR 202.3),
//!   [`DIFFERENT_POWERS`] (CR 208.1), [`total_mana_value_at_most`] (CR 202.3), [`SHARE_A_CARD_TYPE`] (CR 205.2a).
//! - **Targets together:** a rule of the cards together is a set rule (`set_part`, with a `LargestFn` that finds a largest
//!   set it allows), and judges a target slot's targets together too (`TargetSpec::together`, CR 601.2c): "any number of
//!   target creature cards with total mana value X or less" is `.together(select::total_mana_value_at_most(TargetSpec::COUNTED))`,
//!   `TargetSpec::COUNTED` read as the slot's count (the X announced). A quality of each target ("with mana value X or
//!   less") is the slot's filter's, reading `Query::announced_x`, never `together`.
//! - **Every part is downward-closed** (`Part`): any of the cards of a set it allows are allowed too.
//! - **Putting them together:** `Selection::new(count).with(part).with(part).called("noun")`, or a whole rule
//!   `.taking(count)` and `.with(part)` more: `basic_land_cards(up_to(x)).with(DIFFERENT_NAMES)`.
//!
//! **Adding one.** A part is a `SelectFn` - `fn(&dyn Query, &Choice, u32) -> Verdict` - made a `Part` with
//! `cantrip_api::select::part(&(the_fn as SelectFn), n, "words")`; a quality of each card alone is
//! `Verdict::each(choice, |card| ..)`. It reads the game through the `Query` and nothing else, never a captured value: the
//! one number it takes is its data. A rule only one card prints stays in that card's file; one a second printed card uses
//! exactly as written moves here, its doc comment naming both cards, as for any shared mechanic.

pub use cantrip_api::select::{LargestFn, part, set_part, set_tallied, tallied};
use cantrip_api::select::Tally;
use cantrip_api::*;

pub use cantrip_api::select::{Count, Part, Selection};

/// Exactly `n` cards ("discard two cards"). Where an effect that resolves asks it and the rule lets no `n` be chosen, as many as
/// can be are (CR 101.3, 609.3; `choose::select`); a cost is not paid in part (CR 118.3).
pub const fn exactly(n: u32) -> Count {
    Count::Exactly(n)
}

/// From none to `n` cards ("up to two"; a search for cards with a stated quality, which may be left unfound, CR 701.23b).
pub const fn up_to(n: u32) -> Count {
    Count::UpTo(n)
}

/// "Any number of" cards: none, some or all (CR 701.23, 608.2d). Ugin, Eye of the Storms and Nissa, Who Shakes the World
/// search for it; Ao, the Dawn Sky chooses it.
pub const ANY_NUMBER: Count = Count::AnyNumber;

/// `n` cards, or as many as there are to take: a search with no quality to fail at ("search your library for a card",
/// Demonic Tutor; "two cards", CR 701.23b).
pub const fn as_many_as_can(n: u32) -> Count {
    Count::AsManyAsCan(n)
}

fn basic_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| crate::lands::is_basic_land_card(q, card))
}

fn land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Land))
}

fn creature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Creature))
}

fn nonland(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| !q.chars(card).is(CardType::Land))
}

fn permanent_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| crate::targets::is_permanent_card(&q.chars(card)))
}

fn artifact(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Artifact))
}

fn artifact_or_creature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Artifact) || q.chars(card).is(CardType::Creature))
}

fn another_creature_or_artifact(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| id != choice.source && (q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Artifact)))
}

fn another_artifact(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| id != choice.source && q.chars(id).is(CardType::Artifact))
}

fn another_creature_or_enchantment(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| id != choice.source && (q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Enchantment)))
}

fn another_creature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| id != choice.source && q.chars(id).is(CardType::Creature))
}

fn nontoken_creature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| q.chars(id).is(CardType::Creature) && !q.obj(id).token)
}

fn another_permanent(_: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| id != choice.source)
}

fn instant_or_sorcery(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| crate::library::instant_or_sorcery_card(q, card))
}

fn subtype(q: &dyn Query, choice: &Choice, word: u32) -> Verdict {
    let wanted = crate::lands::word(q, choice.source, u16::try_from(word).unwrap_or(u16::MAX));
    Verdict::each(choice, |card| q.chars(card).has_subtype(wanted))
}

fn basic_land_or_subtype_rule(q: &dyn Query, choice: &Choice, word: u32) -> Verdict {
    let wanted = crate::lands::word(q, choice.source, u16::try_from(word).unwrap_or(u16::MAX));
    Verdict::each(choice, |card| crate::lands::is_basic_land_card(q, card) || q.chars(card).has_subtype(wanted))
}

/// Whether `card` is a basic `wanted` card: a card with the basic supertype and the subtype `wanted` (CR 205.4a, 305.6). The
/// subtype is already read through the words of the asking text (`Words::subtype`, CR 612.2).
pub fn is_basic_of_type(q: &dyn Query, card: ObjectId, wanted: Subtype) -> bool {
    let chars = q.chars(card);
    chars.supertypes.basic && chars.has_subtype(wanted)
}

/// The verdict of a rule that takes "a [kind A] card and a [kind B] card", some of that (CR 701.23b: either may be left
/// unfound): the cards chosen are none, one that is either kind, or two where one is each (a card of both kinds may fill
/// either slot), and a card may be added while they still would be. A card's part of this kind calls it from its own
/// `SelectFn` with the two tests, each read through the asking text's words (CR 612.2). Yasharn, Implacable Earth
/// (a basic Forest card and a basic Plains card) and Aang's Journey (a basic land card and a Shrine card) use it.
pub fn one_of_each(choice: &Choice, is_a: impl Fn(ObjectId) -> bool, is_b: impl Fn(ObjectId) -> bool) -> Verdict {
    let fits = |cards: &[ObjectId]| match *cards {
        [] => true,
        [only] => is_a(only) || is_b(only),
        [x, y] => is_a(x) && is_b(y) || is_b(x) && is_a(y),
        _ => false,
    };
    let complete = fits(choice.selected);
    let addable = Bits::of(choice.candidates.len(), |i| {
        let card = choice.candidates[i];
        !choice.selected.contains(&card) && {
            let with: Vec<ObjectId> = choice.selected.iter().copied().chain([card]).collect();
            fits(&with)
        }
    });
    Verdict { complete, addable }
}

fn one_of_each_subtype_rule<const A: u16, const B2: u16>(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let (a, b) = (crate::lands::word(q, choice.source, A), crate::lands::word(q, choice.source, B2));
    one_of_each(choice, |card| q.chars(card).has_subtype(a), |card| q.chars(card).has_subtype(b))
}

struct OneOfEachSubtype<const A: u16, const B2: u16>;

impl<const A: u16, const B2: u16> OneOfEachSubtype<A, B2> {
    const PARTS: &'static [Part] = &[part(&(one_of_each_subtype_rule::<A, B2> as SelectFn), 0, "one of each")];
}

/// "A [subtype A] card and a [subtype B] card" (CR 205.3, 701.23b): up to one of each, as `one_of_each` takes them, each subtype
/// read through the words of the text of the card that asks (CR 612.2). `called` names the cards ("Forest and Plains"). Krosan
/// Verge searches for a Forest card and a Plains card, Corpse Harvester for a Zombie card and a Swamp card.
pub const fn one_card_of_each_subtype<const A: u16, const B2: u16>(called: &'static str) -> Selection {
    Selection::of(up_to(2), OneOfEachSubtype::<A, B2>::PARTS).called(called)
}

/// Three colors packed into a part's number, a byte each (`three_colors`).
const fn pack_three(a: Color, b: Color, c: Color) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16
}

fn unpack_three(n: u32) -> [Color; 3] {
    [0, 8, 16].map(|shift| Color::ALL[((n >> shift) & 0xff) as usize % Color::ALL.len()])
}

/// The three colors of a `three_colors` part as the asking text's words read them (CR 612.2): a text-changing effect that
/// replaces a color word changes the color the slot asks for.
fn three_slots(q: &dyn Query, source: ObjectId, n: u32) -> [Color; 3] {
    let words = q.words(source);
    unpack_three(n).map(|color| words.color(color))
}

/// "A [color A] creature, a [color B] creature, and a [color C] creature" (CR 118.3, 701.21a: the three are sacrificed, or
/// chosen, as one set): one card of each of the three colors, so a card of two of them fills only one slot. Each color is read
/// through the words of the asking text (CR 612.2). Dragon's Herald, Behemoth's Herald, Angel's Herald and Demon's Herald take
/// three creatures of three colors this way (`sacrifice_together`).
pub const fn three_colors(a: Color, b: Color, c: Color, words: &'static str) -> Part {
    set_part(&(three_colors_rule as SelectFn), &(largest_three_colors as LargestFn), pack_three(a, b, c), words)
}

fn three_colors_rule(q: &dyn Query, choice: &Choice, n: u32) -> Verdict {
    let slots = three_slots(q, choice.source, n);
    let mut verdict = one_card_to_a_slot(choice, 3, |card, slot| q.chars(card).colors.has(slots[slot]));
    verdict.complete &= choice.selected.len() == 3;
    verdict
}

/// A largest set of cards that fill the three slots, one card to a slot (`largest_one_card_to_a_slot`).
fn largest_three_colors(q: &dyn Query, choice: &Choice, n: u32) -> Vec<ObjectId> {
    let slots = three_slots(q, choice.source, n);
    largest_one_card_to_a_slot(choice, 3, |card, slot| q.chars(card).colors.has(slots[slot]))
}

/// The verdict of "a [kind A] card, a [kind B] card, and/or a [kind C] card": any of the `slots` kinds, each filled by at most one
/// card and each card filling at most one, `fits(card, slot)` saying which kinds a card is. A card of several kinds fills
/// whichever slot lets the others fill theirs. The cards chosen are complete however few they are; a rule that needs every
/// slot filled adds that itself. `three_colors` (Dragon's Herald) and Kaalia, Zenith Seeker (Angel, Demon, Dragon) use it.
pub fn one_card_to_a_slot(choice: &Choice, slots: usize, fits: impl Fn(ObjectId, usize) -> bool) -> Verdict {
    let complete = fill_slots(choice.selected, slots, &fits, 0);
    let addable = Bits::of(choice.candidates.len(), |i| {
        let card = choice.candidates[i];
        !choice.selected.contains(&card) && {
            let with: Vec<ObjectId> = choice.selected.iter().copied().chain([card]).collect();
            fill_slots(&with, slots, &fits, 0)
        }
    });
    Verdict { complete, addable }
}

/// A largest set of the candidates that fill slots as `one_card_to_a_slot` judges it: the sets that can be matched to the slots
/// form a matroid, so taking each candidate in turn while the cards so far still fill slots is exact.
pub fn largest_one_card_to_a_slot(choice: &Choice, slots: usize, fits: impl Fn(ObjectId, usize) -> bool) -> Vec<ObjectId> {
    let mut chosen: Vec<ObjectId> = Vec::new();
    for &card in choice.candidates {
        chosen.push(card);
        if !fill_slots(&chosen, slots, &fits, 0) {
            chosen.pop();
        }
    }
    chosen
}

/// Whether `cards` can each take a slot not in `taken` (a bit for each), one card to one slot.
fn fill_slots(cards: &[ObjectId], slots: usize, fits: &dyn Fn(ObjectId, usize) -> bool, taken: u32) -> bool {
    let Some((&card, rest)) = cards.split_first() else { return true };
    (0..slots).any(|slot| taken & (1 << slot) == 0 && fits(card, slot) && fill_slots(rest, slots, fits, taken | (1 << slot)))
}

fn basic_land_of_type_rule(q: &dyn Query, choice: &Choice, word: u32) -> Verdict {
    let wanted = crate::lands::word(q, choice.source, u16::try_from(word).unwrap_or(u16::MAX));
    Verdict::each(choice, |card| is_basic_of_type(q, card, wanted))
}

fn mana_value(q: &dyn Query, choice: &Choice, most: u32) -> Verdict {
    Verdict::each(choice, |card| q.mana_value(card) <= most)
}

fn mana_value_is(q: &dyn Query, choice: &Choice, exactly: u32) -> Verdict {
    Verdict::each(choice, |card| q.mana_value(card) == exactly)
}

fn power_is_at_most(q: &dyn Query, choice: &Choice, most: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).power.is_some_and(|power| i64::from(power) <= i64::from(most)))
}

fn has_name(q: &dyn Query, choice: &Choice, card: u32) -> Verdict {
    let wanted = CardId(u16::try_from(card).unwrap_or(u16::MAX));
    Verdict::each(choice, |c| crate::library::object_has_name(q, c, wanted))
}

/// "A basic land card" (CR 205.4a, 305.6): a land card with the basic supertype (`lands::is_basic_land_card`). The basic
/// land fetches (Evolving Wilds, Path to Exile, Ghost Quarter) and Fblthp, Knows the Way search for it.
pub const BASIC_LAND: Part = part(&(basic_land as SelectFn), 0, "");

/// "A land card". Crop Rotation, Expedition Map, Golos, Tireless Pilgrim and Vibrance search for it.
pub const LAND: Part = part(&(land as SelectFn), 0, "");

/// "A Forest card" (CR 205.3i, 305.6): a land card with the subtype Forest, basic or not (a Stomping Ground is one), the type read
/// through the words of the text of the card that asks (CR 612.2) and a card as it is where it is. Nature's Lore, Three Visits and
/// Wood Elves search for it.
pub const FOREST: Part = subtype_card(Subtype::Forest);

/// "A [subtype] card" (CR 205.3, 612.2): a card with `subtype`, the type read through the words of the text of the card that asks
/// and a card as it is where it is. `FOREST` is the Forest card; From Father to Son searches for a Vehicle card, Last Light of
/// Durin's Day for a Dragon card and The Masters of Evil for a Plan card.
pub const fn subtype_card(subtype: Subtype) -> Part {
    part(&(self::subtype as SelectFn), crate::lands::sub(subtype) as u32, "")
}

fn subtype_of_either_rule<const A: u16, const B2: u16>(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let (a, b) = (crate::lands::word(q, choice.source, A), crate::lands::word(q, choice.source, B2));
    Verdict::each(choice, |card| q.chars(card).has_subtype(a) || q.chars(card).has_subtype(b))
}

/// "A [subtype A] or [subtype B] card" (CR 205.3, 612.2): a card with either subtype, each read through the words of the text of
/// the card that asks and a card as it is where it is. Caradora, Heart of Alacria searches for a Mount or Vehicle card, Open the
/// Armory for an Aura or Equipment card.
pub const fn subtype_card_of_either<const A: u16, const B2: u16>() -> Part {
    part(&(subtype_of_either_rule::<A, B2> as SelectFn), 0, "")
}

fn color_rule(q: &dyn Query, choice: &Choice, color: u32) -> Verdict {
    let color = Color::ALL.get(color as usize).copied();
    Verdict::each(choice, |card| color.is_some_and(|color| q.chars(card).colors.has(color)))
}

fn printed_color_rule(q: &dyn Query, choice: &Choice, color: u32) -> Verdict {
    let color = Color::ALL.get(color as usize).map(|&color| q.words(choice.source).color(color));
    Verdict::each(choice, |card| color.is_some_and(|color| q.chars(card).colors.has(color)))
}

/// "[Color]" as a word the asking text prints (CR 105.2, 612.2): an object that is the color that word now is, read through the
/// words of the source's text. "Return a black creature you control" (Skull Collector), "a blue creature" (Trusted Advisor).
pub const fn of_printed_color(color: Color) -> Part {
    part(&(printed_color_rule as SelectFn), color as u32, "")
}

/// "Of [color]" (CR 105.2): an object that is `color`, as it is now. Call the Spirit Dragons puts a counter on a Dragon of each.
pub const fn of_color(color: Color) -> Part {
    part(&(color_rule as SelectFn), color as u32, "")
}

fn either_color_rule<const A: u8, const B: u8>(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let words = q.words(choice.source);
    let (a, b) = (words.color(Color::ALL[A as usize]), words.color(Color::ALL[B as usize]));
    Verdict::each(choice, |card| {
        let colors = q.chars(card).colors;
        colors.has(a) || colors.has(b)
    })
}

/// "[Color A] or [color B]" (CR 105.2, 612.2): an object that is either color, or both, the two colors read through the words of
/// the source's text as `targets::creature_of_either_color` reads them. "A black or red creature you control" (Lava Zombie, Razing
/// Snidd), "a green or white creature card" (Lifebane Zombie); `A` and `B` are `Color`s as `u8`, as in `of_printed_color`.
pub const fn of_either_color<const A: u8, const B: u8>() -> Part {
    part(&(either_color_rule::<A, B> as SelectFn), 0, "")
}

fn controlled_by_chooser(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.controller(card) == choice.chooser)
}

/// "You control" (CR 108.4): a permanent controlled by the player choosing. Call the Spirit Dragons chooses a Dragon with it.
pub const CONTROLLED_BY_YOU: Part = part(&(controlled_by_chooser as SelectFn), 0, "");

/// "An Equipment card" (CR 205.3g, 205.4a): a card with the subtype Equipment, the type read through the words of the text of the
/// card that asks (CR 612.2) and a card as it is where it is. Cloud, Midgar Mercenary and Honored Knight-Captain search for it.
pub const EQUIPMENT: Part = subtype_card(Subtype::Equipment);

/// "A basic land card or a [subtype] card" (CR 205.4a, 205.3i): a basic land card, or a card with `subtype`, the type read through
/// the words of the text of the card that asks (CR 612.2) and a card as it is where it is. `BASIC_LAND_OR_PLANET` is Final Frontier's and Genesis Device's,
/// `BASIC_LAND_OR_DESERT_CARD` Spinewoods Armadillo's and Silver Deputy's.
pub const fn basic_land_or_subtype(subtype: Subtype) -> Part {
    part(&(basic_land_or_subtype_rule as SelectFn), crate::lands::sub(subtype) as u32, "")
}

/// "A basic [subtype] card" (CR 205.4a, 205.3i, 305.6): a card with the basic supertype and `subtype`, the type read through the
/// words of the text of the card that asks (CR 612.2) and a card as it is where it is; a nonbasic land of the type is not one.
/// Clay-Fired Bricks and Oberth-Class Starship search for a basic Plains card (`BASIC_PLAINS_CARD`), Molten Man, Inferno
/// Incarnate for a basic Mountain card (`BASIC_MOUNTAIN_CARD`); Starfield Shepherd and Yasharn test it by hand with
/// `is_basic_of_type`.
pub const fn basic_land_of_type(subtype: Subtype) -> Part {
    part(&(basic_land_of_type_rule as SelectFn), crate::lands::sub(subtype) as u32, "")
}

fn basic_land_of_types_rule<const A: u16, const B2: u16, const C: u16>(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let (a, b, c) = (
        crate::lands::word(q, choice.source, A),
        crate::lands::word(q, choice.source, B2),
        crate::lands::word(q, choice.source, C),
    );
    Verdict::each(choice, |card| is_basic_of_type(q, card, a) || is_basic_of_type(q, card, b) || is_basic_of_type(q, card, c))
}

/// "A basic [type A], [type B], or [type C] card" (CR 205.4a, 205.3i, 305.6): a card with the basic supertype and one of the
/// three land types, each read through the words of the text of the card that asks (CR 612.2) and a card as it is where it is.
/// The Monument cycle searches for it: Abzan, Jeskai, Mardu, Sultai and Temur Monument. The Landscapes (Bountiful Landscape and
/// the rest) print the same "basic [type A], [type B], or [type C] card"; they still search with the legacy `Find` and would move
/// onto this in a follow-up.
pub const fn basic_land_of_types<const A: u16, const B2: u16, const C: u16>() -> Part {
    part(&(basic_land_of_types_rule::<A, B2, C> as SelectFn), 0, "")
}

fn land_with_a_basic_land_type_rule(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let types = crate::lands::BASIC_LAND_TYPES.map(|t| crate::lands::word(q, choice.source, crate::lands::sub(t)));
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.is(CardType::Land) && types.into_iter().any(|t| chars.has_subtype(t))
    })
}

/// "A land card with a basic land type" (CR 205.3i, 305.6): a land card with at least one of Plains, Island, Swamp, Mountain
/// or Forest, basic or not (a Stomping Ground is one; a Command Tower or a Wastes is not), each type read through the words of the
/// text of the card that asks (CR 612.2) and a card as it is where it is. Boseiju, Who Endures and Nervous Gardener search for it.
pub const LAND_WITH_A_BASIC_LAND_TYPE: Part = part(&(land_with_a_basic_land_type_rule as SelectFn), 0, "");

/// "A basic land card or Planet card": Final Frontier and Genesis Device search for it.
pub const BASIC_LAND_OR_PLANET: Part = basic_land_or_subtype(Subtype::Planet);

fn creature_or_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Creature) || q.chars(card).is(CardType::Land))
}

/// "A creature or land card" (CR 205.2a): a card with the card type creature or the card type land, judged by the types it has
/// where it is. Lluwen, Imperfect Naturalist (from the cards milled) and Say Its Name (from the graveyard) print it.
pub const CREATURE_OR_LAND: Part = part(&(creature_or_land as SelectFn), 0, "");

fn artifact_creature_enchantment_or_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.is(CardType::Artifact) || chars.is(CardType::Creature) || chars.is(CardType::Enchantment) || chars.is(CardType::Land)
    })
}

/// "An artifact, creature, enchantment, or land card" (CR 205.2a): a card with any one of those four card types, judged by the
/// types it has where it is. Hypergenesis prints it; a permanent card (`PERMANENT_CARD`) also takes planeswalkers and battles.
pub const ARTIFACT_CREATURE_ENCHANTMENT_OR_LAND: Part = part(&(artifact_creature_enchantment_or_land as SelectFn), 0, "");

/// `count` artifact, creature, enchantment, or land cards: Hypergenesis's and Show and Tell's one, Tempting Wurm's "any
/// number of".
pub const fn artifact_creature_enchantment_or_land_cards(count: Count) -> Selection {
    Selection::of(count, &[ARTIFACT_CREATURE_ENCHANTMENT_OR_LAND]).called("artifact, creature, enchantment, or land")
}

/// "A creature or land card", up to one: the choice may be left empty.
pub const CREATURE_OR_LAND_CARD: Selection = Selection::of(up_to(1), &[CREATURE_OR_LAND]).called("creature or land");

/// "A creature card". Survival of the Fittest, Worldly Tutor and Formidable Speaker search for it.
pub const CREATURE: Part = part(&(creature as SelectFn), 0, "");

fn non_human_creature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let human = q.words(choice.source).subtype(Subtype::Human);
    Verdict::each(choice, |card| q.chars(card).is(CardType::Creature) && !q.chars(card).has_subtype(human))
}
/// "A non-Human creature card" (CR 205.2a, 205.3m): a creature card without the subtype Human, "Human" read through the words
/// of the text of the object asking (CR 612). Kinnan, Bonder Prodigy and Invasion of Ikoria print it.
pub const NON_HUMAN_CREATURE: Part = part(&(non_human_creature as SelectFn), 0, "");

fn legendary_creature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Creature) && q.chars(card).supertypes.legendary)
}

/// "A legendary creature card" (CR 205.4). The Arkenstone's Seek the Heart and The Seriema search for it.
pub const LEGENDARY_CREATURE: Part = part(&(legendary_creature as SelectFn), 0, "");

fn legendary(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).supertypes.legendary)
}

/// "A legendary card" (CR 205.4a), of any card type. Captain Sisay searches for it; with a type or a rule beside it, Sisay,
/// Weatherlight Captain, Templar Knight and Turtles Forever do.
pub const LEGENDARY: Part = part(&(legendary as SelectFn), 0, "");

fn instant_or_flash(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Instant) || q.chars(card).has(Keyword::Flash))
}

/// "An instant card or a card with flash" (CR 205.2a, 702.8a): the card's types and keywords as they are where it is. A card that
/// may be cast as though it had flash (Illusion Spinners) does not have the keyword. Mystical Teachings and Waterlogged Teachings
/// search for it.
pub const INSTANT_OR_FLASH: Part = part(&(instant_or_flash as SelectFn), 0, "");

/// "A nonland card". Reckoner Shakedown chooses one from a revealed hand (`NONLAND_CARD`); Tidehollow Sculler, Elite
/// Spellbinder and Deep Cavern Bat print the same quality.
pub const NONLAND: Part = part(&(nonland as SelectFn), 0, "");

/// "A permanent card" (CR 110.4a): a card that is not an instant or a sorcery - an artifact, battle, creature, enchantment, land or
/// planeswalker card. Cache Grab (from the cards milled) and Eddie Brock (from a hand) print it.
pub const PERMANENT_CARD: Part = part(&(permanent_card as SelectFn), 0, "");

/// "An artifact card". Tinker, Goblin Engineer, Inventors' Fair and Transmute Artifact search for it.
pub const ARTIFACT: Part = part(&(artifact as SelectFn), 0, "");

fn enchantment(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Enchantment))
}

/// "An enchantment" or "an enchantment card" (CR 303). Riptide Chimera returns one, Sterling Grove searches for one.
pub const ENCHANTMENT: Part = part(&(enchantment as SelectFn), 0, "");

fn planeswalker(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Planeswalker))
}
/// "A planeswalker" or "a planeswalker card" (CR 205.2a), as its types are where it is. Arena Rector, Call the Gatewatch and
/// Entrust the Spark print it.
pub const PLANESWALKER: Part = part(&(planeswalker as SelectFn), 0, "");

fn colorless(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).colors.is_empty())
}
/// "Colorless" (CR 105.2c): a card with no color, as its colors are where it is (a card with devoid is colorless in every zone,
/// CR 702.114a). Ugin's Labyrinth and Eye of Ugin print it.
pub const COLORLESS: Part = part(&(colorless as SelectFn), 0, "colorless");

/// "An artifact and/or creature card or permanent": one that is an artifact, a creature, or both (an artifact creature).
/// Kayla's Reconstruction puts them onto the battlefield and Skyship Weatherlight searches for them.
pub const ARTIFACT_OR_CREATURE: Part = part(&(artifact_or_creature as SelectFn), 0, "");

/// "Another creature or artifact": a creature or artifact permanent other than the object whose text asks (`Choice::source`).
/// The Sackville-Bagginses and Automated Warfare System sacrifice one.
pub const ANOTHER_CREATURE_OR_ARTIFACT: Part = part(&(another_creature_or_artifact as SelectFn), 0, "");

/// "Another artifact": an artifact permanent other than the object whose text asks (`Choice::source`). General Traag, Heart of
/// Stone and Megatron, Destructive Force sacrifice one.
pub const ANOTHER_ARTIFACT: Part = part(&(another_artifact as SelectFn), 0, "");

/// "Another creature or enchantment": a creature or enchantment permanent (an enchantment creature is both) other than the object
/// whose text asks (`Choice::source`). Boilerbilges Ripper sacrifices one.
pub const ANOTHER_CREATURE_OR_ENCHANTMENT: Part = part(&(another_creature_or_enchantment as SelectFn), 0, "");

/// "Another creature": a creature permanent other than the object whose text asks (`Choice::source`). Bolg of the North and
/// Sephiroth, Fabled SOLDIER sacrifice one.
pub const ANOTHER_CREATURE: Part = part(&(another_creature as SelectFn), 0, "");

/// "A nontoken creature" (CR 111.1, 205.2a): a creature as its layers make it, that is a card and not a token.
pub const NONTOKEN_CREATURE: Part = part(&(nontoken_creature as SelectFn), 0, "");

/// "Another permanent": any permanent other than the object whose text asks (`Choice::source`), among the permanents the caller
/// lists; a new object that object became is another (CR 400.7). Korvold, Fae-Cursed King and Oath of Lim-Dûl sacrifice one.
pub const ANOTHER_PERMANENT: Part = part(&(another_permanent as SelectFn), 0, "");

/// Whether a permanent is "an artifact, enchantment, or token" (CR 111.1, 205.2a): an artifact or enchantment as its layers make it, or a
/// token of any kind. Bargain's cost, Lich-Knights' Conquest and Malevolent Witchkite ask it.
pub fn is_artifact_enchantment_or_token(q: &dyn Query, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Artifact) || chars.is(CardType::Enchantment) || q.obj(id).token
}

fn artifact_enchantment_or_token(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| is_artifact_enchantment_or_token(q, id))
}

/// "An artifact, enchantment, or token": a permanent that is an artifact, an enchantment, or a token (`is_artifact_enchantment_or_token`).
pub const ARTIFACT_ENCHANTMENT_OR_TOKEN: Part = part(&(artifact_enchantment_or_token as SelectFn), 0, "");

/// "An instant or sorcery card" (CR 205.2a): a card with either type, as its layers make it. Micromancer searches for it, Inspiration from
/// Beyond returns it from the graveyard and Most Decrepit Old Bird puts one milled into the hand.
pub const INSTANT_OR_SORCERY: Part = part(&(instant_or_sorcery as SelectFn), 0, "");

/// "With mana value `most` or less" (CR 202.3), each card's read where it is (an {X} in a library or graveyard is 0, CR
/// 202.3e). Trinket Mage (an artifact card, 1) and Green Sun's Zenith (a green creature card, X) search for it. Of targets,
/// it is the slot's filter's to ask (`TargetSpec::together`): Agadeem's Awakening's "mana value X or less" reads
/// `Query::announced_x` there.
pub const fn mana_value_at_most(most: u32) -> Part {
    part(&(mana_value as SelectFn), most, "with mana value {n} or less")
}

/// "With power `most` or less" (CR 208.1): a card's printed power as it is in the library, read through its characteristics (a card
/// with no power, a noncreature, is never chosen). Water Tribe Rallier (3) and Squad Rallier (2) look through the top of a library for
/// a creature card with it.
pub const fn power_at_most(most: u32) -> Part {
    part(&(power_is_at_most as SelectFn), most, "with power {n} or less")
}

fn power_is_at_least(q: &dyn Query, choice: &Choice, least: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).power.is_some_and(|power| i64::from(power) >= i64::from(least)))
}

/// "With power `least` or greater" (CR 208.1), each object's power as it is (one with no power is never chosen): casualty X's
/// "a creature with power X or greater" (`casualty::X`).
pub const fn power_at_least(least: u32) -> Part {
    part(&(power_is_at_least as SelectFn), least, "with power {n} or greater")
}

fn mana_value_at_least_rule(q: &dyn Query, choice: &Choice, least: u32) -> Verdict {
    Verdict::each(choice, |card| q.mana_value(card) >= least)
}

/// "With mana value `least` or greater" (CR 202.3), each card's read where it is (an {X} in a library or graveyard is 0, CR
/// 202.3e). Fierce Empath searches for a creature card with it.
pub const fn mana_value_at_least(least: u32) -> Part {
    part(&(mana_value_at_least_rule as SelectFn), least, "with mana value {n} or greater")
}

/// "With the same mana value as" a card or permanent, `exactly` (CR 202.3), each card's read where it is (an {X} in a library is
/// 0, CR 202.3e). Drift of Phantasms's transmute and Fleshwrither's transfigure search for it.
pub const fn mana_value_exactly(exactly: u32) -> Part {
    part(&(mana_value_is as SelectFn), exactly, "with mana value {n}")
}

/// "A card named [`card`]" (CR 201.2a): a card that has the name of the card `card`, one of a split card's names included.
/// Ancient Vendetta and The Rise of Sozin's chapter II search for cards "with that name".
pub const fn named(card: CardId) -> Part {
    part(&(has_name as SelectFn), card.0 as u32, "named {card}")
}

fn shares_a_name_with(q: &dyn Query, choice: &Choice, object: u32) -> Verdict {
    Verdict::each(choice, |card| crate::same_name(q, ObjectId(object), card))
}

/// "With the same name as that [card, spell or permanent]" (CR 201.2a), `object` being that one wherever it now is: a card shares a
/// name with it if any name of one is a name of the other, so a split card's two halves both count, on either side (`named` asks for
/// one printed name, which a split card's own is not). Infernal Tutor, Assembly Hall, Secret Salvage, Canoptek Wraith and
/// Mishra, Artificer Prodigy search with it.
pub const fn same_name_as(object: ObjectId) -> Part {
    part(&(shares_a_name_with as SelectFn), object.0, "with the same name")
}

fn different_names(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let chosen: Vec<Vec<&'static str>> = choice.selected.iter().map(|&c| crate::library::object_names(q, c)).collect();
    let apart = |a: &[&'static str], b: &[&'static str]| !a.iter().any(|name| b.contains(name));
    // CR 201.2b: each has at least one name, and no two of them a name in common.
    let complete = chosen.iter().enumerate().all(|(i, names)| !names.is_empty() && chosen[..i].iter().all(|other| apart(names, other)));
    let addable = Bits::of(choice.candidates.len(), |i| {
        let names = crate::library::object_names(q, choice.candidates[i]);
        !names.is_empty() && chosen.iter().all(|other| apart(&names, other))
    });
    Verdict { complete, addable }
}

/// Whether each card, given by the wanted colors it is (bits by color), can be taken as a different one of the colors.
fn one_color_each(colors: &[u8], taken: u8) -> bool {
    match colors.split_first() {
        None => true,
        Some((&mine, rest)) => Color::ALL.into_iter().any(|c| mine & !taken & (1 << c as u8) != 0 && one_color_each(rest, taken | 1 << c as u8)),
    }
}

/// "A [color] card, a [color] card, and a [color] card" of one search, the colors those of `WANTED` (bits of `Color as u8`)
/// (CR 701.23): the cards chosen are each one of those, a different one each, and a multicolored card fills any one of its
/// colors' places without limiting the others (the rulings). Each color word is read as the source's text has it (CR 612.2).
/// Any of the cards of such a set are such a set too, so each may be left unfound (CR 701.23b).
fn one_card_of_each_color<const WANTED: u8>(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let words = q.words(choice.source);
    let slots = |cards: &[ObjectId]| {
        cards
            .iter()
            .map(|&card| {
                let colors = q.chars(card).colors;
                Color::ALL.into_iter().filter(|&c| WANTED & (1 << c as u8) != 0 && colors.has(words.color(c))).fold(0u8, |bits, c| bits | 1 << c as u8)
            })
            .collect::<Vec<u8>>()
    };
    let addable = Bits::of(choice.candidates.len(), |i| {
        let with: Vec<ObjectId> = choice.selected.iter().copied().chain([choice.candidates[i]]).collect();
        !choice.selected.contains(&choice.candidates[i]) && one_color_each(&slots(&with), 0)
    });
    Verdict { complete: one_color_each(&slots(choice.selected), 0), addable }
}

const BLACK_GREEN_BLUE: u8 = 1 << Color::Black as u8 | 1 << Color::Green as u8 | 1 << Color::Blue as u8;

/// "A black card, a green card, and a blue card", a different card each. Lotuslight Dancers prints it.
pub const ONE_CARD_EACH_OF_BLACK_GREEN_AND_BLUE: Part = part(&(one_card_of_each_color::<BLACK_GREEN_BLUE> as SelectFn), 0, "a black, a green and a blue card");

/// "A white card, a blue card, a black card, a red card, and a green card", a different card each. Conflux prints it.
pub const ONE_CARD_OF_EACH_COLOR: Part = part(&(one_card_of_each_color::<0b11111> as SelectFn), 0, "a white, a blue, a black, a red and a green card");

/// "With different names" (CR 201.2b): each card chosen has a name, and no two of them a name in common - a split card
/// shares a name with a card named for either half (CR 201.2a, `same_name`). Fblthp, Knows the Way and Gifts Ungiven
/// search for cards with different names; Behold the Sinister Six! targets "up to six target creature cards with different
/// names".
pub const DIFFERENT_NAMES: Part = set_part(&(different_names as SelectFn), &(largest_different_names as LargestFn), 0, "with different names");

/// A largest set of cards with different names: the most cards no two of which share a name. A card's names are its own
/// (CR 201.2a-b: a split card's halves', a Room's doors'), and no name is two printed cards', so the cards that share names fall
/// into groups each within the names of one printed card (two for a split card or a Room, five at most): a largest set is
/// the largest of each group together, each found by trying the sets of names the group's cards have.
fn largest_different_names(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    let name_sets: Vec<Vec<&'static str>> = choice.candidates.iter().map(|&c| crate::library::object_names(q, c)).collect();
    largest_name_set(&name_sets).into_iter().map(|i| choice.candidates[i]).collect()
}

/// Indices of a largest set of objects whose name sets have no names in common (CR 201.2a-b). Used by
/// `DIFFERENT_NAMES` and `lands::differently_named_lands` (Emil, Vastlands Roamer).
pub fn largest_name_set(name_sets: &[Vec<&'static str>]) -> Vec<usize> {
    let cards: Vec<(usize, &[&'static str])> =
        name_sets.iter().enumerate().filter(|(_, names)| !names.is_empty()).map(|(i, names)| (i, names.as_slice())).collect();
    // The names, and the group each is in, joined through the cards that have several.
    let mut names: Vec<&'static str> = Vec::new();
    for &(_, own) in &cards {
        for &name in own {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    fn root(group: &mut [usize], mut i: usize) -> usize {
        while group[i] != i {
            group[i] = group[group[i]];
            i = group[i];
        }
        i
    }
    let index = |name: &str| names.iter().position(|&n| n == name).unwrap_or(0);
    let mut group: Vec<usize> = (0..names.len()).collect();
    for &(_, own) in &cards {
        for pair in own.windows(2) {
            let (a, b) = (root(&mut group, index(pair[0])), root(&mut group, index(pair[1])));
            group[a] = b;
        }
    }
    let mut kept: Vec<usize> = Vec::new();
    for r in 0..names.len() {
        if root(&mut group, r) != r {
            continue;
        }
        // The group's names, and each different set of them a card has (with the first such card), as sets of their places.
        let members: Vec<usize> = (0..names.len()).filter(|&i| root(&mut group, i) == r).collect();
        let mut sets: Vec<(Vec<usize>, usize)> = Vec::new();
        for &(i, own) in &cards {
            if root(&mut group, index(own[0])) != r {
                continue;
            }
            let mut set: Vec<usize> = own.iter().filter_map(|&name| members.iter().position(|&x| x == index(name))).collect();
            set.sort();
            set.dedup();
            if !sets.iter().any(|(s, _)| *s == set) {
                sets.push((set, i));
            }
        }
        kept.extend(most_apart(&sets, members.len()));
    }
    kept.sort();
    kept
}

/// The cards of the most of `sets` (sets of a group's `names` places, each with its card) no two of which share a name: each
/// tried in turn with what it leaves, remembered by the names used - as many tries as there are sets of names among the
/// group's cards, which the one printed card the group's names are bounds (CR 201.2a-b).
fn most_apart(sets: &[(Vec<usize>, usize)], names: usize) -> Vec<usize> {
    type Memo = std::collections::HashMap<(usize, Vec<bool>), usize>;
    fn go(sets: &[(Vec<usize>, usize)], at: usize, used: &mut Vec<bool>, memo: &mut Memo) -> usize {
        if at == sets.len() {
            return 0;
        }
        if let Some(&n) = memo.get(&(at, used.clone())) {
            return n;
        }
        let skip = go(sets, at + 1, used, memo);
        let take = if sets[at].0.iter().all(|&n| !used[n]) {
            sets[at].0.iter().for_each(|&n| used[n] = true);
            let n = 1 + go(sets, at + 1, used, memo);
            sets[at].0.iter().for_each(|&n| used[n] = false);
            n
        } else {
            0
        };
        let best = skip.max(take);
        memo.insert((at, used.clone()), best);
        best
    }
    let mut memo = Memo::new();
    let mut used = vec![false; names];
    let mut chosen = Vec::new();
    for at in 0..sets.len() {
        if !sets[at].0.iter().all(|&n| !used[n]) {
            continue;
        }
        let best = go(sets, at, &mut used, &mut memo);
        sets[at].0.iter().for_each(|&n| used[n] = true);
        let taking = 1 + go(sets, at + 1, &mut used, &mut memo);
        if taking == best {
            chosen.push(sets[at].1);
        } else {
            sets[at].0.iter().for_each(|&n| used[n] = false);
        }
    }
    chosen
}

/// Whether some one creature type is among `types` of every object (none chosen share every type): "share a creature type".
fn shares_a_creature_type(selected: &[SubtypeSet]) -> bool {
    Subtype::CREATURE_TYPES.iter().any(|&t| selected.iter().all(|s| s.has(t)))
}

/// An object with `candidate` for subtypes may be added to `selected`: it has a creature type all of them have.
fn may_join(selected: &[SubtypeSet], candidate: SubtypeSet) -> bool {
    Subtype::CREATURE_TYPES.iter().any(|&t| selected.iter().all(|s| s.has(t)) && candidate.has(t))
}

fn share_a_creature_type(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let selected: Vec<SubtypeSet> = choice.selected.iter().map(|&c| q.chars(c).subtypes).collect();
    let complete = shares_a_creature_type(&selected);
    let addable = Bits::of(choice.candidates.len(), |i| may_join(&selected, q.chars(choice.candidates[i]).subtypes));
    Verdict { complete, addable }
}

/// A largest set that shares a creature type: the candidates of the creature type the most of them have.
fn largest_sharing_a_creature_type(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    let with = |t: Subtype| choice.candidates.iter().copied().filter(|&c| q.chars(c).subtypes.has(t)).collect::<Vec<_>>();
    Subtype::CREATURE_TYPES.iter().map(|&t| with(t)).max_by_key(Vec::len).unwrap_or_default()
}

/// "That share a creature type" (CR 205.3m, 205.2): some one creature type is a type of every object chosen, each read where it
/// is (a changeling has them all, CR 702.73a). A single object shares a type with itself, any of the objects of a set that
/// shares one share it too, and with nothing chosen yet every type is shared, so only a creature type of its own is wanted of
/// an object. Unbury's "two target creature cards that share a creature type" and Secret Tunnel's "two target creatures you
/// control that share a creature type" print it of targets.
pub const SHARE_A_CREATURE_TYPE: Part =
    set_part(&(share_a_creature_type as SelectFn), &(largest_sharing_a_creature_type as LargestFn), 0, "that share a creature type");

fn different_mana_values(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let chosen: Vec<u32> = choice.selected.iter().map(|&c| q.mana_value(c)).collect();
    let complete = chosen.iter().enumerate().all(|(i, v)| !chosen[..i].contains(v));
    let addable = Bits::of(choice.candidates.len(), |i| !chosen.contains(&q.mana_value(choice.candidates[i])));
    Verdict { complete, addable }
}

/// "With different mana values" (CR 202.3): no two of the cards chosen have the same mana value, each read where it is (an
/// {X} in a library or graveyard is 0, CR 202.3e). Long Rest's "X target cards with different mana values" and Agadeem's
/// Awakening's "any number of target creature cards that each have a different mana value X or less" (its "X or less" the
/// slot's filter's) print it of targets.
pub const DIFFERENT_MANA_VALUES: Part =
    set_part(&(different_mana_values as SelectFn), &(largest_different_mana_values as LargestFn), 0, "with different mana values");

fn different_powers(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let chosen: Vec<Option<i32>> = choice.selected.iter().map(|&c| q.chars(c).power).collect();
    let complete = chosen.iter().enumerate().all(|(i, v)| !chosen[..i].contains(v));
    let addable = Bits::of(choice.candidates.len(), |i| !chosen.contains(&q.chars(choice.candidates[i]).power));
    Verdict { complete, addable }
}

fn largest_different_powers(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    cantrip_api::select::largest_distinct(choice, |c| q.chars(c).power)
}

/// "With different powers" (CR 208.1): no two of the objects chosen have the same power, each read as it is where it is (a
/// characteristic-defining ability counts in a library too, CR 208.2a). Threats Undetected and Rip, Spawn Hunter print it of
/// cards in a library, Sigardian Zealot of creatures on the battlefield.
pub const DIFFERENT_POWERS: Part =
    set_part(&(different_powers as SelectFn), &(largest_different_powers as LargestFn), 0, "with different powers");

/// Whether some one card type is a type of every one of `objects`, each read as it is where it is (CR 205.2a, 205.2); vacuously
/// so of none. `SHARE_A_CARD_TYPE`, All Good Things' "all cards exiled with this Saga share a card type" and, of each two of
/// the cards milled, The Tale of Tamiyo's "two cards that share a card type were milled this way" use it.
pub fn objects_share_a_card_type(q: &dyn Query, objects: &[ObjectId]) -> bool {
    CardType::ALL.into_iter().any(|t| objects.iter().all(|&c| q.chars(c).is(t)))
}

fn share_a_card_type(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let all_have = |t: CardType| choice.selected.iter().all(|&c| q.chars(c).is(t));
    let complete = objects_share_a_card_type(q, &choice.selected);
    let addable = Bits::of(choice.candidates.len(), |i| {
        let candidate = q.chars(choice.candidates[i]);
        choice.selected.is_empty() || CardType::ALL.into_iter().any(|t| all_have(t) && candidate.is(t))
    });
    Verdict { complete, addable }
}

/// "That share a card type" (CR 205.2a, 205.2): some one card type is a type of every object chosen, each read as it is where
/// it is. A single object shares a type with itself, and any of the objects of a set that does share one share it too.
/// Burglar's Plot's "two target nonland permanents that share a card type" and Shifting Loyalties' "two target permanents
/// that share a card type" print it of targets.
pub const SHARE_A_CARD_TYPE: Part = set_part(&(share_a_card_type as SelectFn), &(largest_sharing_a_card_type as LargestFn), 0, "that share a card type");

/// A largest set that shares a card type: the candidates of the card type the most of them have.
fn largest_sharing_a_card_type(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    let with = |t: CardType| choice.candidates.iter().copied().filter(|&c| q.chars(c).is(t)).collect::<Vec<_>>();
    CardType::ALL.into_iter().map(with).max_by_key(Vec::len).unwrap_or_default()
}

/// The card types a permanent can have as a permanent (CR 110.4): "artifact, battle, creature, enchantment, land, and planeswalker".
/// Kindred is a card type and no permanent type.
const PERMANENT_TYPES: [CardType; 6] =
    [CardType::Artifact, CardType::Battle, CardType::Creature, CardType::Enchantment, CardType::Land, CardType::Planeswalker];

fn share_a_permanent_type(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let shared: Vec<CardType> = PERMANENT_TYPES.into_iter().filter(|&t| choice.selected.iter().all(|&c| q.chars(c).is(t))).collect();
    let addable = Bits::of(choice.candidates.len(), |i| {
        let candidate = q.chars(choice.candidates[i]);
        shared.iter().any(|&t| candidate.is(t))
    });
    Verdict { complete: !shared.is_empty(), addable }
}

/// A largest set that shares a permanent type: the candidates of the permanent type the most of them have.
fn largest_sharing_a_permanent_type(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    let with = |t: CardType| choice.candidates.iter().copied().filter(|&c| q.chars(c).is(t)).collect::<Vec<_>>();
    PERMANENT_TYPES.into_iter().map(with).max_by_key(Vec::len).unwrap_or_default()
}

/// "That share a permanent type" (CR 110.4): `SHARE_A_CARD_TYPE` of the six permanent types alone, so two Kindred permanents with no other
/// type in common don't. Role Reversal prints it of targets.
pub const SHARE_A_PERMANENT_TYPE: Part =
    set_part(&(share_a_permanent_type as SelectFn), &(largest_sharing_a_permanent_type as LargestFn), 0, "that share a permanent type");

fn different_controllers(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let chosen: Vec<PlayerId> = choice.selected.iter().map(|&c| q.controller(c)).collect();
    let complete = chosen.iter().enumerate().all(|(i, p)| !chosen[..i].contains(p));
    let addable = Bits::of(choice.candidates.len(), |i| !chosen.contains(&q.controller(choice.candidates[i])));
    Verdict { complete, addable }
}

/// A largest set controlled by different players: the first permanent of each controller.
fn largest_different_controllers(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    cantrip_api::select::largest_distinct(choice, |c| q.controller(c))
}

/// "Controlled by different players" (CR 601.2c): no two of the permanents chosen are under one player's control, judged again as the
/// spell or ability resolves, a permanent that has left read as it last was (CR 608.2b, Run Away Together's ruling). Run Away Together,
/// Kitsune, Dragon's Daughter and Modify Memory print it of targets.
pub const CONTROLLED_BY_DIFFERENT_PLAYERS: Part =
    set_part(&(different_controllers as SelectFn), &(largest_different_controllers as LargestFn), 0, "controlled by different players");

/// A largest set with different mana values: the first card of each mana value.
fn largest_different_mana_values(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    cantrip_api::select::largest_distinct(choice, |c| q.mana_value(c))
}

/// A largest set within a total mana value: the cards of the smallest mana values while they fit.
fn largest_within_total(q: &dyn Query, choice: &Choice, most: u32) -> Vec<ObjectId> {
    cantrip_api::select::largest_within(choice, |c| u64::from(q.mana_value(c)), u64::from(most))
}

fn total_mana_value(q: &dyn Query, choice: &Choice, most: u32) -> Verdict {
    let total: u64 = choice.selected.iter().map(|&c| u64::from(q.mana_value(c))).sum();
    let left = u64::from(most).saturating_sub(total);
    Verdict { complete: total <= u64::from(most), addable: Bits::of(choice.candidates.len(), |i| u64::from(q.mana_value(choice.candidates[i])) <= left) }
}

/// "With total mana value `most` or less" (CR 202.3): the mana values of the cards chosen, each read where it is (an {X} in
/// a library or graveyard is 0, CR 202.3e), add up to at most `most`. Michelangelo's Technique (up to two, 6), Lively Dirge
/// (up to two, 4) and Ao, the Dawn Sky (any number, 4) print it of cards chosen; The Rise of Sozin's Fire Lord Sozin
/// (any number, X), Patch Up (up to three, 3) and Kairi, the Swirling Sky (any number, 6) of targets.
pub const fn total_mana_value_at_most(most: u32) -> Part {
    set_tallied(&(total_mana_value as SelectFn), &(largest_within_total as LargestFn), most, "with total mana value {n} or less", Tally::ManaValueAtMost)
}

fn power(q: &dyn Query, id: ObjectId) -> i64 {
    i64::from(q.chars(id).power.unwrap_or(0))
}

/// The judge of `total_power_at_most`. A creature is addable while some answer still holds the creatures chosen with it: when the total,
/// with every negative power not yet chosen taken as well, stays within `most` once the creature's own power (if positive) is
/// counted. Picking addable creatures in any order then reaches every answer, and the negative ones can be added at any time.
fn total_power(q: &dyn Query, choice: &Choice, most: u32) -> Verdict {
    let total: i64 = choice.selected.iter().map(|&c| power(q, c)).sum();
    let unchosen_negative: i64 = choice.candidates.iter().filter(|c| !choice.selected.contains(c)).map(|&c| power(q, c).min(0)).sum();
    Verdict {
        complete: total <= i64::from(most),
        addable: Bits::of(choice.candidates.len(), |i| total + unchosen_negative + power(q, choice.candidates[i]).max(0) <= i64::from(most)),
    }
}

/// A largest set within a total power: every creature with power 0 or less, which only make room, and then those of the smallest
/// powers while they fit.
fn largest_within_total_power(q: &dyn Query, choice: &Choice, most: u32) -> Vec<ObjectId> {
    let room: u64 = choice.candidates.iter().map(|&c| power(q, c).min(0).unsigned_abs()).sum();
    cantrip_api::select::largest_within(choice, |c| power(q, c).max(0).unsigned_abs(), u64::from(most) + room)
}

/// "With total power `most` or less" (CR 208.1, 107.1b): the powers of the creatures or creature cards chosen, each as it is where it is,
/// add up to at most `most`, a negative power taking away from the total. With a negative power among them that is not
/// downward-closed - a 5/5 and a -2/2 are an answer to 4 though the 5/5 alone is not - so an addable creature may leave the set
/// incomplete until the negative one is added too; without one it is, as every other part here. Slaughter the Strong and
/// Destined Confrontation (any number, 4) print it of creatures chosen (`keep_creatures`), Nethroi, Apex of Death (any number,
/// 10) of target creature cards. As the rule of a target slot it goes with a minimum of 0: `largest_within_total_power` may name a set
/// whose subsets are not all answers, so it says how many fit, not which smaller number does.
pub const fn total_power_at_most(most: u32) -> Part {
    set_part(&(total_power as SelectFn), &(largest_within_total_power as LargestFn), most, "with total power {n} or less")
}

/// "A card", any of them, which a search with no quality takes if there is one (CR 701.23b): Demonic Tutor, Vampiric Tutor,
/// Diabolic Intent, Entomb and Imperial Seal search for it.
pub const CARD: Selection = cards(as_many_as_can(1));

/// "A basic land card", which may be left unfound (CR 701.23b): the basic land fetches (Evolving Wilds, Path to Exile,
/// Summon Fenrir, Ghost Quarter).
pub const BASIC_LAND_CARD: Selection = basic_land_cards(up_to(1));

/// "A land card", which may be left unfound (CR 701.23b): Crop Rotation, Expedition Map, Golos, Tireless Pilgrim and Vibrance.
pub const LAND_CARD: Selection = land_cards(up_to(1));

/// "A creature card", which may be left unfound (CR 701.23b): Survival of the Fittest, Worldly Tutor and Formidable Speaker.
pub const CREATURE_CARD: Selection = creature_cards(up_to(1));

/// "An artifact card", which may be left unfound (CR 701.23b): Tinker, Goblin Engineer and Inventors' Fair.
pub const ARTIFACT_CARD: Selection = artifact_cards(up_to(1));

/// "You may choose a nonland card from it" (a revealed or looked-at hand): Reckoner Shakedown, and Deep Cavern Bat's "you
/// may exile a nonland card from it".
pub const NONLAND_CARD: Selection = Selection::of(up_to(1), &[NONLAND]).called("nonland");

/// `count` cards, any of them: Demonic Tutor's "a card" (`CARD`), Ugin, Eye of the Storms' "any number of" cards.
pub const fn cards(count: Count) -> Selection {
    Selection::new(count)
}

/// `count` basic land cards: Settle the Wreckage's "that many basic land cards", Fblthp, Knows the Way's "up to X" (with
/// `DIFFERENT_NAMES`), the basic land fetches' one (`BASIC_LAND_CARD`).
pub const fn basic_land_cards(count: Count) -> Selection {
    Selection::of(count, &[BASIC_LAND]).called("basic land")
}

/// "A basic land card or Planet card", which may be left unfound (CR 701.23b): Final Frontier and Genesis Device.
pub const BASIC_LAND_OR_PLANET_CARD: Selection = Selection::of(up_to(1), &[BASIC_LAND_OR_PLANET]).called("basic land or Planet");

/// "A basic land card or a Desert card", which may be left unfound (CR 701.23b): Spinewoods Armadillo and Silver Deputy.
pub const BASIC_LAND_OR_DESERT_CARD: Selection = Selection::of(up_to(1), &[basic_land_or_subtype(Subtype::Desert)]).called("basic land or Desert");

/// "A basic land card or Cave card", which may be left unfound (CR 701.23b): Compass Gnome and Scampering Surveyor.
pub const BASIC_LAND_OR_CAVE_CARD: Selection = Selection::of(up_to(1), &[basic_land_or_subtype(Subtype::Cave)]).called("basic land or Cave");

/// "A basic Plains card", which may be left unfound (CR 701.23b): Clay-Fired Bricks and Oberth-Class Starship.
pub const BASIC_PLAINS_CARD: Selection = Selection::of(up_to(1), &[basic_land_of_type(Subtype::Plains)]).called("basic Plains");

/// "A basic Mountain card", which may be left unfound (CR 701.23b): Molten Man, Inferno Incarnate and The Naked Time.
pub const BASIC_MOUNTAIN_CARD: Selection = Selection::of(up_to(1), &[basic_land_of_type(Subtype::Mountain)]).called("basic Mountain");

/// "A basic Forest card", which may be left unfound (CR 701.23b): Field Trip and Glimpse the Core search for it.
pub const BASIC_FOREST_CARD: Selection = Selection::of(up_to(1), &[basic_land_of_type(Subtype::Forest)]).called("basic Forest");

/// `count` Forest cards: Wood Elves's one (`FOREST_CARD`), which may be left unfound (CR 701.23b).
pub const fn forest_cards(count: Count) -> Selection {
    Selection::of(count, &[FOREST]).called("Forest")
}

/// "A Forest card", which may be left unfound (CR 701.23b): Nature's Lore, Three Visits and Wood Elves search for it.
pub const FOREST_CARD: Selection = forest_cards(up_to(1));

const PLAINS: Part = subtype_card(Subtype::Plains);

/// `count` Plains cards (CR 205.3i, 305.6): land cards with the subtype Plains, basic or not, the type read through the words of the
/// text of the card that asks (CR 612.2). Boreas Charger searches for as many as a difference in lands.
pub const fn plains_cards(count: Count) -> Selection {
    Selection::of(count, &[PLAINS]).called("Plains")
}

/// "A Plains card", which may be left unfound (CR 701.23b): Flagstones of Trokair, Claim Jumper,
/// Cartographer's Hawk and Deep Gnome Terramancer search for it.
pub const PLAINS_CARD: Selection = plains_cards(up_to(1));

/// "An Equipment card", which may be left unfound (CR 701.23b): Cloud, Midgar Mercenary and Honored Knight-Captain search for it.
pub const EQUIPMENT_CARD: Selection = Selection::of(up_to(1), &[EQUIPMENT]).called("Equipment");

/// "A Food card" (CR 205.3g), a token or not, which may be left unfound (CR 701.23b) or unchosen: Bristlebud Farmer and Provisions Merchant
/// sacrifice one and Courier of Comestibles searches for one.
pub const FOOD_CARD: Selection = Selection::of(up_to(1), &[subtype_card(Subtype::Food)]).called("Food");

/// "A land card with a basic land type", which may be left unfound (CR 701.23b): Boseiju, Who Endures and Nervous Gardener search for it.
pub const LAND_WITH_A_BASIC_LAND_TYPE_CARD: Selection = Selection::of(up_to(1), &[LAND_WITH_A_BASIC_LAND_TYPE]).called("land with a basic land type");

/// `count` land cards: Crop Rotation's and Expedition Map's one (`LAND_CARD`), and Hexhaven Invigorator's "up to that many
/// land cards".
pub const fn land_cards(count: Count) -> Selection {
    Selection::of(count, &[LAND]).called("land")
}

/// "A legendary creature card", which may be left unfound (CR 701.23b): The Arkenstone's Seek the Heart and The Seriema.
pub const LEGENDARY_CREATURE_CARD: Selection = Selection::of(up_to(1), &[LEGENDARY_CREATURE]).called("legendary creature");

/// "An instant card or a card with flash", which may be left unfound (CR 701.23b): Mystical Teachings and Waterlogged Teachings
/// search for it.
pub const INSTANT_OR_FLASH_CARD: Selection = Selection::of(up_to(1), &[INSTANT_OR_FLASH]).called("instant or flash");

/// `count` creature cards: Survival of the Fittest's and Worldly Tutor's one (`CREATURE_CARD`).
pub const fn creature_cards(count: Count) -> Selection {
    Selection::of(count, &[CREATURE]).called("creature")
}

/// `count` of "another creature or artifact" (CR 701.21a), chosen as an effect resolves: The Sackville-Bagginses's and
/// Automated Warfare System's "you may sacrifice" is `up_to(1)`.
pub const fn another_creature_or_artifact_permanents(count: Count) -> Selection {
    Selection::of(count, &[ANOTHER_CREATURE_OR_ARTIFACT]).called("other creature or artifact")
}

/// `count` of "another artifact" (CR 701.21a), chosen as an effect resolves: the "you may sacrifice" of General Traag, Heart of Stone
/// and Megatron, Destructive Force is `up_to(1)`.
pub const fn another_artifact_permanents(count: Count) -> Selection {
    Selection::of(count, &[ANOTHER_ARTIFACT]).called("other artifact")
}

/// `count` of "another creature or enchantment" (CR 701.21a), chosen as an effect resolves: Boilerbilges Ripper's "you may
/// sacrifice" is `up_to(1)`.
pub const fn another_creature_or_enchantment_permanents(count: Count) -> Selection {
    Selection::of(count, &[ANOTHER_CREATURE_OR_ENCHANTMENT]).called("other creature or enchantment")
}

/// `count` of "an artifact or creature" (CR 701.21a), chosen as an effect resolves: In the Pale Moonlight's chapter III and
/// Buzzard-Wasp Colony's "you may sacrifice" is `up_to(1)`.
pub const fn artifact_or_creature_permanents(count: Count) -> Selection {
    Selection::of(count, &[ARTIFACT_OR_CREATURE]).called("artifact or creature")
}

/// `count` of "another creature" (CR 701.21a), chosen as an effect resolves: Bolg of the North's and Sephiroth, Fabled SOLDIER's
/// "you may sacrifice" is `up_to(1)`.
pub const fn another_creature_permanents(count: Count) -> Selection {
    Selection::of(count, &[ANOTHER_CREATURE]).called("other creature")
}

/// `count` of "another permanent" (CR 701.21a), chosen as an effect resolves: Korvold, Fae-Cursed King's "sacrifice another
/// permanent" is `as_many_as_can(1)`, Oath of Lim-Dûl's "sacrifice a permanent other than this enchantment" for each life lost
/// `as_many_as_can` that many.
pub const fn another_permanents(count: Count) -> Selection {
    Selection::of(count, &[ANOTHER_PERMANENT]).called("other permanent")
}

/// `count` of "a nontoken creature" (CR 111.1, 701.21a), chosen as an effect resolves from the permanents of the player who chooses:
/// up to one where a player may sacrifice one, or does "unless they sacrifice" one. Fandaniel, Telophoroi Ascian and Indoraptor, the
/// Perfect Hybrid print it.
pub const fn nontoken_creature_permanents(count: Count) -> Selection {
    Selection::of(count, &[NONTOKEN_CREATURE]).called("nontoken creature")
}

/// `count` of "a creature you control" (CR 608.2d), chosen as an effect resolves from the creatures their controller has: the
/// caller lists those permanents. Titan of Industry's shield counter and Humiliate's +1/+1 counter are put on one.
pub const fn creature_permanents(count: Count) -> Selection {
    Selection::of(count, &[CREATURE]).called("creature you control")
}

/// `count` instant or sorcery cards: Micromancer's one (with `mana_value_exactly(1)`), Inspiration from Beyond's and Most Decrepit Old Bird's one.
pub const fn instant_or_sorcery_cards(count: Count) -> Selection {
    Selection::of(count, &[INSTANT_OR_SORCERY]).called("instant or sorcery")
}

/// `count` artifact cards: Tinker's and Goblin Engineer's one (`ARTIFACT_CARD`), and Trinket Mage's one with
/// `mana_value_at_most(1)`.
pub const fn artifact_cards(count: Count) -> Selection {
    Selection::of(count, &[ARTIFACT]).called("artifact")
}

/// "An enchantment card", which may be left unfound (CR 701.23b): Zur the Enchanter (with mana value 3 or less) and Academy Rector
/// search for it.
pub const ENCHANTMENT_CARD: Selection = Selection::of(up_to(1), &[ENCHANTMENT]).called("enchantment");

/// "A planeswalker card", up to one: a search may leave it unfound (CR 701.23b), and "you may sacrifice a planeswalker" be declined.
/// Arena Rector and Call the Gatewatch search for it; Entrust the Spark sacrifices one and searches for one.
pub const PLANESWALKER_CARD: Selection = Selection::of(up_to(1), &[PLANESWALKER]).called("planeswalker");

#[cfg(test)]
mod name_set_tests {
    use super::largest_name_set;

    #[test]
    fn largest_name_set_handles_overlapping_and_nameless_objects() {
        let names = [
            vec!["A", "B"],
            vec!["A"],
            vec!["B"],
            vec!["C"],
            vec![],
        ];
        assert_eq!(largest_name_set(&names), vec![1, 2, 3]);
    }
}

#[cfg(test)]
mod share_a_creature_type_tests {
    use super::{may_join, shares_a_creature_type};
    use cantrip_api::{Subtype, SubtypeSet};

    /// With a Goblin and an Elf chosen no type is shared, so no object may join them; with only the Goblin chosen a Goblin
    /// may join and an Elf may not; with nothing chosen any creature may.
    #[test]
    fn an_object_may_join_only_if_it_has_a_type_every_chosen_object_has() {
        let goblin = SubtypeSet::of(&[Subtype::Goblin]);
        let elf = SubtypeSet::of(&[Subtype::Elf]);
        let goblin_elf = SubtypeSet::of(&[Subtype::Goblin, Subtype::Elf]);
        assert!(may_join(&[], elf));
        assert!(may_join(&[goblin], goblin) && may_join(&[goblin], goblin_elf));
        assert!(!may_join(&[goblin], elf), "an Elf shares nothing with a Goblin");
        assert!(!may_join(&[goblin, elf], goblin_elf), "no type is on both chosen objects");
        assert!(shares_a_creature_type(&[goblin, goblin_elf]) && !shares_a_creature_type(&[goblin, elf]));
    }
}
