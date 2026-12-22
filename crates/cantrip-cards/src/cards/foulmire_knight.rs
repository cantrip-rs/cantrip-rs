use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You draw a card and you lose 1 life." (CR 121.1, 119.3): the card is drawn, then 1 life is lost
/// (`effects::draw_a_card_and_lose_1_life`). The Adventure is an instant with no target; it is then exiled (CR 716.3d).
pub static PROFANE_INSIGHT: CardDef = CardDef {
    spell: spell(&[], effects::draw_a_card_and_lose_1_life),
    ..oracle::PROFANE_INSIGHT
};

/// Deathtouch (CR 702.2) is a keyword from the content JSON, so this creature has no ability of its own. It can be cast from hand,
/// or from exile after Profane Insight resolves (CR 716.3d).
pub static CARD: CardDef = CardDef {
    adventure: Some(&PROFANE_INSIGHT),
    ..oracle::FOULMIRE_KNIGHT
};

pub static EXTRA: &[&CardDef] = &[&PROFANE_INSIGHT];
