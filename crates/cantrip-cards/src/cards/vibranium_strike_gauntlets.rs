use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, attached_object, equip};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{grant_delayed_ability, have_trample, plus_pt};
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{self, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Equipped creature ... has trample and [the ability]" (CR 613.1f, 113.6): both are abilities, one effect in one layer.
fn have_trample_and_the_draw_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_trample(view, source, chars);
    grant_delayed_ability(view, source, chars);
}

/// Equipment with Flash: the equipped creature gets +3/+0 and has trample and the granted combat-damage draw (CR 613.1f,
/// 613.4c, 121.1, 702.8a); when it enters it attaches to target creature you control (CR 701.3b); Equip {3} (CR 702.6a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, attach_to_target, "When this Equipment enters, attach it to target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{3}"), "Equip {3}"),
    ],
    // The equipped creature's own ability: its controller draws a card.
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        effects::draw_a_card,
        "Whenever this creature deals combat damage to a player, draw a card.",
    )],
    statics: &[
        static_ability(
            Layer::Ability,
            attached_object,
            have_trample_and_the_draw_ability,
            "Equipped creature gets +3/+0 and has trample and \"Whenever this creature deals combat damage to a player, draw a card.\"",
        ),
        static_ability(
            Layer::PtModify,
            attached_object,
            plus_pt::<3, 0>,
            "Equipped creature gets +3/+0 and has trample and \"Whenever this creature deals combat damage to a player, draw a card.\"",
        )
        .continues(),
    ],
    ..oracle::VIBRANIUM_STRIKE_GAUNTLETS
};
