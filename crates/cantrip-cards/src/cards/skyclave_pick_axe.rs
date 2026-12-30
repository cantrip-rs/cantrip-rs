use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, equip};
use cantrip_mechanics::triggers::{LANDFALL, THIS_ENTERS};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // CR 701.3b: it is attached only if the target is still a legal one as this resolves; nothing is otherwise. Attaching it
        // as it enters is not equipping, so no mana is paid (ruling 2020-09-25).
        triggered(THIS_ENTERS, attach_to_target, "When this Equipment enters, attach it to target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        // The bonus goes to the creature it is attached to as the ability resolves; with none, no creature gets it (ruling 2020-09-25).
        triggered(LANDFALL, effects::attached_creature_gets::<2, 2>, "Landfall \u{2014} Whenever a land you control enters, equipped creature gets +2/+2 until end of turn."),
        equip(mana("{2}{G}"), "Equip {2}{G} ({2}{G}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    ..oracle::SKYCLAVE_PICK_AXE
};
