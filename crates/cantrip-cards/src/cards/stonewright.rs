use cantrip_api::*;
use cantrip_mechanics::{effects, soulbond, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its two triggered abilities.
    abilities: &soulbond::SOULBOND,
    // "{R}: This creature gets +1/+0 until end of turn." (CR 602.1): an activated ability with a cost and an effect. The
    // creature that has it, not Stonewright, is the one it pumps ("this creature").
    delayed: &[ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn.")],
    // "As long as Stonewright is paired with another creature, each of those creatures has ..." (CR 702.95b pairs them;
    // CR 613.1f, layer 6).
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Stonewright is paired with another creature, each of those creatures has \"{R}: This creature gets +1/+0 until end of turn.\"",
    )],
    ..oracle::STONEWRIGHT
};
