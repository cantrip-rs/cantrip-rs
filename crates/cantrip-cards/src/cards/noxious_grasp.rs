use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature or planeswalker that's green or white" (CR 115.1, 105.2): a creature or planeswalker on the battlefield that is
/// green, white, or both, the colours read through the words of the spell's text (CR 612.2).
fn green_or_white_creature_or_planeswalker(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let words = q.words(asker.source);
    let (green, white) = (words.color(Color::Green), words.color(Color::White));
    (targets::CREATURE_OR_PLANESWALKER.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(green) || q.chars(id).colors.has(white))
}

const GREEN_OR_WHITE_CREATURE_OR_PLANESWALKER: TargetSpec = target(green_or_white_creature_or_planeswalker);

/// "Destroy target creature or planeswalker that's green or white. You gain 1 life." (CR 701.8a, 119.3, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[GREEN_OR_WHITE_CREATURE_OR_PLANESWALKER], effects::destroy_first_target_and_gain_life::<1>),
    ..oracle::NOXIOUS_GRASP
};
