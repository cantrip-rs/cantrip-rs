use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Flesh Flayer — When this creature enters, mill three cards." (CR 701.17a, 207.2c): the ability word Flesh Flayer is only a
/// label, so the ability is the controller's enters trigger milling three. Lifelink is on the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::you_mill::<3>, "Flesh Flayer — When this creature enters, mill three cards.")],
    ..oracle::FLAYED_ONE
};
