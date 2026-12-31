use cantrip_api::*;
use cantrip_mechanics::attach;
use cantrip_mechanics::library::search_aura_or_equipment_to_hand;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// The Adventure (CR 716): Search your library for an Aura or Equipment card, reveal it, put it into your hand, then shuffle.
fn birthright_boon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_aura_or_equipment_to_hand(g, item.controller, item.object)?;
    Ok(())
}

pub static BIRTHRIGHT_BOON: CardDef = CardDef { spell: spell(&[], birthright_boon), ..oracle::BIRTHRIGHT_BOON };

pub static CARD: CardDef = CardDef {
    // "Other creatures you control get +1/+0 for each Aura and Equipment attached to Kellan" (CR 613.4c, layer 7c): the shared
    // count in `attach`, which Heavenly Blademaster's +1/+1 also uses.
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_you_control,
        attach::plus_pt_per_auras_and_equipment_attached_to::<1, 0>,
        "Other creatures you control get +1/+0 for each Aura and Equipment attached to Kellan.",
    )],
    adventure: Some(&BIRTHRIGHT_BOON),
    ..oracle::KELLAN_THE_FAE_BLOODED
};

pub static EXTRA: &[&CardDef] = &[&BIRTHRIGHT_BOON];
