use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, scry 3." (CR 701.22a): the controller looks at the top three cards and puts any number of them
/// on the bottom and the rest on top in any order.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::scry(g, item, 3), "When this creature enters, scry 3. (Look at the top three cards of your library, then put any number of them on the bottom and the rest on top in any order.)"),
    ],
    ..oracle::AUGURY_OWL
};
