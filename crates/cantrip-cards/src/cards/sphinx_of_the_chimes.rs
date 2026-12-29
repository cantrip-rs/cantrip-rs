use cantrip_api::*;
use cantrip_api::pay::{chosen::DISCARD, PayPart, PayParts};
use cantrip_api::select::{set_part, Choice, LargestFn, Part, SelectFn, Verdict};
use cantrip_mechanics::{effects, library, targets::filters};
use cantrip_oracle as oracle;

/// "With the same name" (CR 201.2a): some one name is a name of every card chosen, a split card having the names of both halves.
fn share_a_name(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let chosen: Vec<_> = choice.selected.iter().map(|&card| library::object_names(q, card)).collect();
    let shared = |name: &&'static str| chosen.iter().all(|names| names.contains(name));
    let complete = chosen.first().is_none_or(|names| names.iter().any(shared));
    let addable = Bits::of(choice.candidates.len(), |i| library::object_names(q, choice.candidates[i]).iter().any(shared));
    Verdict { complete, addable }
}

/// A largest set with the same name: the cards of the name the most of them have.
fn largest_sharing_a_name(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    let of = |name: &'static str| choice.candidates.iter().copied().filter(|&card| library::object_names(q, card).contains(&name)).collect::<Vec<_>>();
    let names = choice.candidates.iter().flat_map(|&card| library::object_names(q, card));
    names.map(of).max_by_key(Vec::len).unwrap_or_default()
}

static SAME_NAME: Part = set_part(&(share_a_name as SelectFn), &(largest_sharing_a_name as LargestFn), 0, "with the same name");

/// "Discard two nonland cards with the same name" (CR 118.3, 701.9a).
const DISCARD_A_PAIR: Cost = Cost {
    parts: PayParts::of(PayPart { filter: Some(filters::nonland), together: Some(&SAME_NAME), ..PayPart::new(&DISCARD, 2) }),
    ..Cost::NONE
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        DISCARD_A_PAIR,
        |g, item| effects::draw(g, item, 4),
        "Discard two nonland cards with the same name: Draw four cards.",
    )],
    ..oracle::SPHINX_OF_THE_CHIMES
};
