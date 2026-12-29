use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// Loxodon Restorer ({4}{W}{W}, convoke, 3/4): "When this creature enters, you gain 4 life." Convoke is the card's
/// `"convoke": true` in the content JSON; the ETB trigger is Honey Mammoth's gain-life trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::gain_life(g, item, 4), "When this creature enters, you gain 4 life."),
    ],
    ..oracle::LOXODON_RESTORER
};
