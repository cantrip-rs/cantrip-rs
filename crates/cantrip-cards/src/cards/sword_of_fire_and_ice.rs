use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{protection, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature ... has protection from red and from blue." (CR 702.16, layer 6): the first part of the one effect the
/// +2/+2 continues (CR 613.6).
fn protection_from_red_and_blue(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Red as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Blue as u8 }>(view, source, chars);
}

/// "This Equipment deals 2 damage to any target and you draw a card." (CR 120.3, 121.1, 608.2c): one instruction, the damage
/// dealt by the Equipment (as it last was if it has left, CR 113.7a). With its only target illegal the ability does not
/// resolve, so nothing is drawn (CR 608.2b).
fn deals_two_and_you_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.damage(item.object, item.target(0), 2);
        g.draw(item.controller, 1);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            deals_two_and_you_draw,
            "Whenever equipped creature deals combat damage to a player, this Equipment deals 2 damage to any target and you draw a card.",
        )
        .targets(&[targets::ANY]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, protection_from_red_and_blue, "Equipped creature has protection from red and from blue."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2.").continues(),
    ],
    ..oracle::SWORD_OF_FIRE_AND_ICE
};
