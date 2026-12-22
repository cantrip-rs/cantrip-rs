use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::statics::have_flying;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this Equipment enters, create a Treasure token" (CR 111.10a): one, for the ability's controller.
fn create_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_treasure(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, create_treasure, "When this Equipment enters, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        equip(mana("{2}"), "Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying, "Equipped creature has flying."),
    ],
    ..oracle::GILDED_PINIONS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
