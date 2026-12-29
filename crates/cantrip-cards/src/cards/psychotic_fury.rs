use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target multicolored creature" (CR 115.1, 105.2b): a creature on the battlefield with two or more colors as the layers give it now.
fn multicolored_creature_filter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.iter().count() >= 2)
}

const MULTICOLORED_CREATURE: TargetSpec = target(multicolored_creature_filter);

/// "Target multicolored creature gains double strike until end of turn. Draw a card." (CR 611.2a, 121.1). With the only target illegal
/// the spell does not resolve, so nothing is drawn then (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike]).0 }>(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[MULTICOLORED_CREATURE], effect), ..oracle::PSYCHOTIC_FURY };
