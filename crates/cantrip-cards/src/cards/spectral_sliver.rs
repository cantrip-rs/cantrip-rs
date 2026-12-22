use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

/// "All Sliver creatures have "{2}: This creature gets +1/+1 until end of turn."" (CR 613.1f, layer 6): each Sliver creature
/// on the battlefield, under either player's control, this one among them, the type read through the words of the source's
/// text (CR 612.2). The granted ability is each creature's own, so it pumps the creature that has it.
pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{2}"), effects::this_gets::<1, 1>, "{2}: This creature gets +1/+1 until end of turn.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::has_delayed_ability::<0>,
        "All Sliver creatures have \"{2}: This creature gets +1/+1 until end of turn.\"",
    )],
    ..oracle::SPECTRAL_SLIVER
};
