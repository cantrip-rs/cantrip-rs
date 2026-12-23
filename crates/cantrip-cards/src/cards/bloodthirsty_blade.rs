use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "Equipped creature gets +2/+0 and is goaded." (CR 701.15a): the goad is read by `attach::attached_to_it`, the creature this
/// Equipment is attached to, and the goader is the Equipment's controller (CR 701.15b). The Equipment is not an Equip ability
/// (its controller may attach it to an opponent's creature at sorcery speed), so the attach is `attach_to_target` and not `equip`.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), attach::attach_to_target, "{1}: Attach this Equipment to target creature an opponent controls. Activate only as a sorcery.")
        .sorcery_speed()
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 0>, "Equipped creature gets +2/+0.")],
    goads: &[attach::attached_to_it],
    ..oracle::BLOODTHIRSTY_BLADE
};
