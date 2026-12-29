use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    // The ability the equipped creature has (CR 613.1f), its own, so its controller controls and pays for it (CR 113.8).
    delayed: &[ability(cost("{2}").and(TAP), effects::tap_targets, "{2}, {T}: Tap target creature.").targets(&[targets::CREATURE])],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_delayed_ability::<0>,
        "Equipped creature has \"{2}, {T}: Tap target creature.\"",
    )],
    ..oracle::SIREN_SONG_LYRE
};
