use cantrip_api::*;
use cantrip_mechanics::{lands, statics, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Gain control of target creature. It becomes a Vampire in addition to its other types." Two sentences, two continuous
/// effects: the control change (layer 2, CR 613.1b) and then, at a later timestamp, the added creature type (layer 4,
/// CR 613.1d, 205.1b). Neither has a duration (the ruling; CR 611.2a), so both outlast the Vampire. The type is read through
/// the words of this card's text (CR 612.2). With the target gone the ability does nothing (CR 608.2b).
fn captivate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
    g.end_sentence();
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    g.add_effect(item.object, creature, EffectKind::AddSubtype(vampire), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>,
        statics::plus_pt::<1, 1>,
        "Other Vampire creatures you control get +1/+1.",
    )],
    abilities: &[ability(
        tap_untapped(5, untapped_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>),
        captivate,
        "Tap five untapped Vampires you control: Gain control of target creature. It becomes a Vampire in addition to its other types.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CAPTIVATING_VAMPIRE
};
