use cantrip_api::*;
use cantrip_mechanics::attach::{equip, equip_quality};
use cantrip_mechanics::targets::creature_of_subtype_you_control;
use cantrip_mechanics::{effects, lands};
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "Shaman, Warlock, or Wizard creature you control" (CR 702.6a, 205.3m): any one of the three, each word read through the
/// text of the Equipment (CR 612.2); a changeling is all three.
fn shaman_warlock_or_wizard_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    creature_of_subtype_you_control::<{ lands::sub(Subtype::Shaman) }>(q, asker, t)
        || creature_of_subtype_you_control::<{ lands::sub(Subtype::Warlock) }>(q, asker, t)
        || creature_of_subtype_you_control::<{ lands::sub(Subtype::Wizard) }>(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::draw_that_many,
            "Whenever equipped creature deals combat damage to a player, you draw that many cards.",
        )
        .damage_amount(),
        equip(mana("{4}"), "Equip {4}"),
        equip_quality(mana("{1}"), &[target(shaman_warlock_or_wizard_you_control)], "Equip Shaman, Warlock, or Wizard {1}"),
    ],
    ..oracle::ROBE_OF_THE_ARCHMAGI
};
