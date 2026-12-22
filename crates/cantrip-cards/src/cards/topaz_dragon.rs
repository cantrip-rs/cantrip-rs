use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// The Adventure, Entropic Cloud: "Creatures you control gain deathtouch until end of turn." (CR 611.2, 702.2)
pub static ENTROPIC_CLOUD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>),
    ..oracle::ENTROPIC_CLOUD
};

/// Flying and deathtouch are keywords from the content JSON; the card has no text of its own.
pub static CARD: CardDef = CardDef {
    adventure: Some(&ENTROPIC_CLOUD),
    ..oracle::TOPAZ_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&ENTROPIC_CLOUD];
