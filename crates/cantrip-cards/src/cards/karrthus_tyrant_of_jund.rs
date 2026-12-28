use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers};
use cantrip_oracle as oracle;

/// "When Karrthus enters, gain control of all Dragons, then untap all Dragons." (CR 603.1, 613.1b, 701.26b, 101.4): the Dragons
/// are every Dragon on the battlefield as the trigger resolves, whoever controls it. One action takes them all at once
/// (`gain_control_of_all`, CR 603.2c) and states no duration, so the control lasts after Karrthus leaves the battlefield; then
/// the same set untaps together. The subtype is read through the words of Karrthus's text (CR 612.2).
fn take_and_untap_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let dragons: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(dragon)).collect();
    g.gain_control_of_all(item.object, &dragons, item.controller, Duration::Indefinite);
    g.untap_together(&dragons);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        take_and_untap_dragons,
        "When Karrthus enters, gain control of all Dragons, then untap all Dragons.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Dragon) }>,
        statics::have_haste,
        "Other Dragon creatures you control have haste.",
    )],
    ..oracle::KARRTHUS_TYRANT_OF_JUND
};
