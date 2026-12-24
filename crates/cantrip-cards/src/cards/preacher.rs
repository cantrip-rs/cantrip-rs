use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "{T}: For as long as this creature remains tapped, gain control of target creature of an opponent's choice they control." (CR 608.2, 611.2a).
fn as_long_as_creature_remains(
    g: &mut dyn Game,
    item: &StackItem,
) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::WhileSourceTapped);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                TAP,
                as_long_as_creature_remains,
                "{T}: For as long as this creature remains tapped, gain control of target creature of an opponent's choice they control.",
            )
            .targets(&[targets::CREATURE_OF_AN_OPPONENTS_CHOICE_THEY_CONTROL]),
    ],
    may_not_untap: true,
    ..oracle::PREACHER
};
