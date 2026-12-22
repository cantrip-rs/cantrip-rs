use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // This land enters tapped with two charge counters on it (CR 614.1d, 614.1c, 122.6).
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::Charge as usize }, 2>),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        mana_ability(TAP.and(remove_counters(CounterKind::Charge, 1)), add_any_color(1), "{T}, Remove a charge counter from this land: Add one mana of any color."),
    ],
    ..oracle::VIVID_MEADOW
};
