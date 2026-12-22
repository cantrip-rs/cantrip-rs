use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with flying." (CR 701.8, 608.2b): its one target is a creature with flying, checked as the Adventure
/// resolves. With no such creature left it does nothing, and as its only target is illegal the card goes to the graveyard rather
/// than exile (CR 716.3d), so the creature cannot be cast from there.
pub static WEB_SHOT: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], effects::destroy_first_target),
    ..oracle::WEB_SHOT
};

/// Reach (CR 702.17) is a keyword from the content JSON, so this creature has no ability of its own. Its Adventure, Web Shot, is
/// exiled as it resolves (CR 716.3d), and the creature can then be cast from exile for its own cost.
pub static CARD: CardDef = CardDef {
    adventure: Some(&WEB_SHOT),
    ..oracle::ETTERCAP
};

pub static EXTRA: &[&CardDef] = &[&WEB_SHOT];
