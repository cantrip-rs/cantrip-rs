use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{counters, protection, triggers};
use cantrip_oracle as oracle;

/// "... has protection from white and from blue" (CR 702.16a, layer 6); the +2/+2 is the PtModify part of the same effect.
fn protection_from_white_and_blue(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::White as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Blue as u8 }>(view, source, chars);
}

/// "Put a +1/+1 counter on a creature you control, then proliferate." (CR 608.2c, 701.34a): the creature is chosen as the
/// ability resolves, not targeted; the counter is on it before anything is chosen for the proliferate. With no creature
/// the proliferate still happens.
fn counter_then_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters::put_on_creature_you_control(g, item, CounterKind::PlusOne, 1)?;
    g.end_sentence();
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            counter_then_proliferate,
            "Whenever equipped creature deals combat damage to a player, put a +1/+1 counter on a creature you control, then proliferate.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, protection_from_white_and_blue, "has protection from white and from blue."),
        static_ability(Layer::PtModify, attached_object, cantrip_mechanics::statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2.").continues(),
    ],
    ..oracle::SWORD_OF_TRUTH_AND_JUSTICE
};
