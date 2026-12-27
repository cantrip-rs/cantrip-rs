use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap target creature you control and target creature of an opponent's choice they control. Those creatures fight each other."
/// Each target still legal is tapped (CR 608.2b); they fight only if both are (CR 701.14b, the 2007 ruling).
/// That is checked once, before the tap, which may give one of them hexproof.
fn tap_both_then_they_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let fighters = targets::object(g, item, 0).zip(targets::object(g, item, 1));
    effects::tap_targets(g, item)?;
    g.end_sentence();
    if let Some((yours, theirs)) = fighters {
        g.fight(yours, theirs);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}, {T}"),
        tap_both_then_they_fight,
        "{3}, {T}: Tap target creature you control and target creature of an opponent's choice they control. Those creatures fight each other.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OF_AN_OPPONENTS_CHOICE_THEY_CONTROL])],
    ..oracle::MAGUS_OF_THE_ARENA
};
