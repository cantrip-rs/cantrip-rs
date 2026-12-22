use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with power 4 or greater." (CR 701.8, 608.2b): the one target is checked as Chop Down resolves, so a creature
/// whose power has dropped below 4 is no longer a legal target. With no legal target the card goes to the graveyard, not exile (CR 716.3d).
pub static CHOP_DOWN: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_4_OR_GREATER], effects::destroy_first_target),
    ..oracle::CHOP_DOWN
};

/// "{1}{W}, {T}: Tap target creature." (CR 602.2, 701.26a): the cost is paid by mana and by tapping this creature, which needs it to have
/// been under your control since your most recent turn began (CR 302.6). Only the one target is chosen.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}, {T}"), effects::tap_targets, "{1}{W}, {T}: Tap target creature.").targets(&[targets::CREATURE])],
    adventure: Some(&CHOP_DOWN),
    ..oracle::GIANT_KILLER
};

pub static EXTRA: &[&CardDef] = &[&CHOP_DOWN];
