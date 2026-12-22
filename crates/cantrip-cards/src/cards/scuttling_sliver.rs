use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

/// "Sliver creatures you control have "{2}: Untap this creature."" (CR 613.1f, layer 6): each Sliver creature its controller
/// controls, this one among them, gets the ability as its own, so it untaps the creature that has it.
pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{2}"), effects::untap_self, "{2}: Untap this creature.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::has_delayed_ability::<0>,
        "Sliver creatures you control have \"{2}: Untap this creature.\"",
    )],
    ..oracle::SCUTTLING_SLIVER
};
