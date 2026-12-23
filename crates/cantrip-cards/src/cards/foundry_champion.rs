use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals damage to any target equal to the number of creatures you control." The count is taken as the
/// ability resolves, this creature included while it is on the battlefield; the target is dealt nothing if it is gone.
/// The two pumps are the activated abilities printed on the card (CR 602.1, 613.4c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::damage_first_target_by_creatures_you_control,
            "When this creature enters, it deals damage to any target equal to the number of creatures you control.",
        )
        .targets(&[targets::ANY]),
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn."),
        ability(cost("{W}"), effects::this_gets::<0, 1>, "{W}: This creature gets +0/+1 until end of turn."),
    ],
    ..oracle::FOUNDRY_CHAMPION
};
