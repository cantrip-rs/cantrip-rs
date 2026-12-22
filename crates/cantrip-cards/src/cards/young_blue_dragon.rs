use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry 1, then draw a card." (CR 701.22, 121.1): the scry is done in full, then the card is drawn (`effects::scry_then_draw`).
/// The Adventure is a sorcery with no target; it is then exiled (CR 716.3d).
pub static SAND_AUGURY: CardDef = CardDef {
    spell: spell(&[], effects::scry_then_draw::<1>),
    ..oracle::SAND_AUGURY
};

/// Flying (CR 702.9) is a keyword from the content JSON, so this creature has no ability of its own. It can be cast from hand, or
/// from exile after Sand Augury resolves (CR 716.3d).
pub static CARD: CardDef = CardDef {
    adventure: Some(&SAND_AUGURY),
    ..oracle::YOUNG_BLUE_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&SAND_AUGURY];
