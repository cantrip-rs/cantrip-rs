use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature enters tapped." (CR 614.1d)
    enters: Some(mana::enters_tapped),
    // "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[triggered(triggers::THIS_DEALT_DAMAGE, effects::untap_self, "Whenever this creature is dealt damage, untap it.")],
    ..oracle::DEEP_SLUMBER_TITAN
};
