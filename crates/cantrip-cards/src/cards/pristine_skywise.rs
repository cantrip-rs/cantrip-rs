use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, untap this creature. It gains protection from the color of your choice until end of
/// turn." (CR 603.1, 702.16a, 611.2a)
fn untap_then_gain_protection_from_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_self(g, item)?;
    effects::this_creature_gains_protection_from_chosen_color(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST,
        untap_then_gain_protection_from_chosen_color,
        "Whenever you cast a noncreature spell, untap this creature. It gains protection from the color of your choice until end of turn.",
    )],
    ..oracle::PRISTINE_SKYWISE
};
