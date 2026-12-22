use cantrip_api::*;
use cantrip_mechanics::{effects, soulbond, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its pairing, made when either creature enters.
    abilities: &soulbond::SOULBOND,
    // The ability each creature of the pair has (CR 613.1f, 113.6): an activated ability whose cost is mana alone, with no tap
    // symbol, so a tapped creature can still activate it (CR 602.2). It untaps the creature that has it (CR 701.26b), which
    // does nothing to an untapped one.
    delayed: &[ability(cost("{2}{U}"), effects::untap_self, "{2}{U}: Untap this creature.")],
    // "As long as Galvanic Alchemist is paired with another creature, each of those creatures has ..." (CR 702.95b pairs them;
    // CR 613.1f, layer 6).
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Galvanic Alchemist is paired with another creature, each of those creatures has \"{2}{U}: Untap this creature.\"",
    )],
    ..oracle::GALVANIC_ALCHEMIST
};
