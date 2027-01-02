use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

// "Each Human creature you control has "{R}, {T}: This creature deals 1 damage to any target."" (CR 613.1f, layer 6):
// the granted ability is an activated ability of each Human the source's controller controls, so a non-Human creature is untouched.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Human) }>,
        statics::grant_delayed_ability,
        "Each Human creature you control has \"{R}, {T}: This creature deals 1 damage to any target.\"",
    )],
    delayed: &[ability(
        cost("{R}").and(TAP),
        effects::damage_first_target::<1>,
        "{R}, {T}: This creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::TITAN_OF_ETERNAL_FIRE
};
