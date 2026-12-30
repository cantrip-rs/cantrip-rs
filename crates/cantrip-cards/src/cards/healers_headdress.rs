use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

const EQUIPPED: &str = "Equipped creature gets +0/+2 and has \"{T}: Prevent the next 1 damage that would be dealt to any target this turn.\"";

/// "Equipped creature gets +0/+2 and has '{T}: Prevent the next 1 damage ...'" (CR 613.1f, 613.4c, 113.10): one effect, its ability in
/// layer 6 and its toughness in layer 7c. The ability is the creature's: its controller activates it by tapping the creature
/// (CR 302.6, 602.2), and the creature is its source.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}{W}"), attach_to_target, "{W}{W}: Attach this Equipment to target creature you control.").targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{1}"), "Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    delayed: &[ability(
        TAP,
        prevention::prevent_the_next_damage_to_first_target::<1>,
        "{T}: Prevent the next 1 damage that would be dealt to any target this turn.",
    )
    .targets(&[targets::ANY])],
    statics: &[
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, EQUIPPED),
        static_ability(Layer::PtModify, attached_object, plus_pt::<0, 2>, EQUIPPED).continues(),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to any target this turn.")],
    ..oracle::HEALERS_HEADDRESS
};
