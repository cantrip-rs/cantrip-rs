use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_n(Mana::C, 2).only_for(ManaRestriction::ARTIFACT_SPELLS_OR_ABILITIES_OF_ARTIFACTS),
        "{T}: Add {C}{C}. Spend this mana only to cast artifact spells or activate abilities of artifacts.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::equipped_creatures_you_control,
        statics::have_flying_and_haste,
        "Equipped creatures you control have flying and haste.",
    )],
    ..oracle::DALAKOS_CRAFTER_OF_WONDERS
};
