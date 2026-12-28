use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{R}, Discard a card at random: This creature gets +3/+0 until end of turn." (CR 602.2, 118.3)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(discard_cards_at_random(1)),
        effects::this_gets::<3, 0>,
        "{R}, Discard a card at random: This creature gets +3/+0 until end of turn.",
    )],
    ..oracle::FRENETIC_OGRE
};
