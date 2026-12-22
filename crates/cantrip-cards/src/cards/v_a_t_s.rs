use cantrip_api::select::{Choice, LargestFn, SelectFn, Verdict, set_part};
use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "With equal toughness" (CR 601.2c, 208.1): the creatures chosen all have one toughness, as it is now; a single creature always
/// does. The core judges it again as the spell resolves, over the targets still legal alone: if those no longer all have equal
/// toughness, none is a legal target and the spell doesn't resolve (CR 608.2b, ruling 2024-03-08).
fn equal_toughness(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let first = choice.selected.first().map(|&c| q.chars(c).toughness);
    let complete = choice.selected.iter().all(|&c| Some(q.chars(c).toughness) == first);
    let addable = Bits::of(choice.candidates.len(), |i| first.is_none_or(|t| q.chars(choice.candidates[i]).toughness == t));
    Verdict { complete, addable }
}

/// A largest set the rule allows: the creatures of the toughness the most of them have.
fn largest_equal_toughness(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    let alike = |c: ObjectId| choice.candidates.iter().copied().filter(|&o| q.chars(o).toughness == q.chars(c).toughness).collect::<Vec<_>>();
    choice.candidates.iter().map(|&c| alike(c)).max_by_key(Vec::len).unwrap_or_default()
}

const EQUAL_TOUGHNESS: Part = set_part(&(equal_toughness as SelectFn), &(largest_equal_toughness as LargestFn), 0, "with equal toughness");

pub static CARD: CardDef = CardDef {
    // Split second (CR 702.61a): the core enforces it while this is on the stack.
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(
        &[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE }.together(EQUAL_TOUGHNESS)],
        effects::destroy_each_target,
    ),
    ..oracle::V_A_T_S
};
