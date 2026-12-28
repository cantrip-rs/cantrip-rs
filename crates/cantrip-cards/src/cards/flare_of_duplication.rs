use cantrip_api::*;
use cantrip_mechanics::{copy, cost_reduction, targets};
use cantrip_oracle as oracle;

/// "You may sacrifice a nontoken red creature rather than pay this spell's mana cost" (CR 118.9, 701.21a): an alternative cost of
/// the spell, so the mana cost is not paid. "Copy target instant or sorcery spell. You may choose new targets for the copy" (CR
/// 707.10c): the copy is made and its controller may change its targets.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], copy::copy_target_spell),
    ways: &[way(Cost::sacrifice(1, targets::filters::nontoken_creature_of_color::<{ cost_reduction::color(Color::Red) }>), ZoneKind::Hand, "Sacrifice a nontoken red creature")],
    ..oracle::FLARE_OF_DUPLICATION
};
