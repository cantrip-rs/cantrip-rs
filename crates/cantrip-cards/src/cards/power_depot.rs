use cantrip_api::*;
use cantrip_mechanics::{mana, modular};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This land enters tapped" and modular 1's counter (CR 614.1c-d, 702.43a).
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::PlusOne as usize }, 1>),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::ARTIFACT_SPELLS_OR_ABILITIES_OF_ARTIFACTS),
            "{T}: Add one mana of any color. Spend this mana only to cast artifact spells or activate abilities of artifacts.",
        ),
        modular::trigger("Modular (When this land is put into a graveyard, you may put its +1/+1 counters on target artifact creature.)"),
    ],
    ..oracle::POWER_DEPOT
};
