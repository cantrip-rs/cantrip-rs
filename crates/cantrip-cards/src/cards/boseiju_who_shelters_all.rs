use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "If that mana is spent on an instant or sorcery spell, that spell can't be countered" (CR 106.6): an effect of the mana
/// itself, on whichever cost of the spell it pays (the 2004-12-01 ruling). It may be spent on anything else as well.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(
        TAP.and(life(2)),
        add(Mana::C).only_for(ManaRestriction::InstantOrSorceryUncounterable),
        "{T}, Pay 2 life: Add {C}. If that mana is spent on an instant or sorcery spell, that spell can't be countered.",
    )],
    ..oracle::BOSEIJU_WHO_SHELTERS_ALL
};
