use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{4}{B}, {T}: Creatures you control get +1/+0 and gain menace until end of turn." (CR 611.2c, 702.111)
/// "{1}{G}, {T}: You gain 2 life." (CR 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{4}{B}, {T}"),
            effects::creatures_you_control_get_and_gain::<1, 0, { Keywords::of(&[Keyword::Menace]).0 }>,
            "{4}{B}, {T}: Creatures you control get +1/+0 and gain menace until end of turn. (They can't be blocked except by two or more creatures.)",
        ),
        ability(cost("{1}{G}, {T}"), effects::gain_life_amount::<2>, "{1}{G}, {T}: You gain 2 life."),
    ],
    ..oracle::SWARM_GUILDMAGE
};
