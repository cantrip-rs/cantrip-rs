use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Wax: "Target creature gets +2/+2 until end of turn."
pub static WAX: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets::<2, 2>), ..oracle::WAX };

/// Wane: "Destroy target enchantment."
pub static WANE: CardDef = CardDef { spell: spell(&[targets::ENCHANTMENT], effects::destroy_first_target), ..oracle::WANE };

pub static CARD: CardDef = CardDef { split: Some((&WAX, &WANE)), ..oracle::WAX_WANE };

pub static EXTRA: &[&CardDef] = &[&WAX, &WANE];
