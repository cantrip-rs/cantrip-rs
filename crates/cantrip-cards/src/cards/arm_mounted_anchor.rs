use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_menace, plus_pt};
use cantrip_mechanics::{draw_then_discard_two_unless_discarding, hand, triggers};
use cantrip_oracle as oracle;

/// "This ability costs {2} less to activate if you have one or fewer cards in hand" (CR 601.2f, 602.2b): asked as the equip
/// ability is activated, counting the cards in its controller's hand then. Generic mana only (CR 118.7a).
fn equip_costs_two_less_if_one_or_fewer_cards(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    if hand::has_one_or_fewer_cards(q, asker.controller) {
        CostDelta::less(2)
    } else {
        CostDelta::NONE
    }
}

/// "Draw two cards. Then discard two cards unless you discard a Pirate card." The player decides as the discard is made
/// (CR 608.2d) between one Pirate card and two cards of any kind, whether or not the hand holds a Pirate card (CR 400.2). "Pirate" is
/// a word of this text (CR 612.2).
fn draw_two_then_discard_two_unless_a_pirate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let pirate = g.words(item.object).subtype(Subtype::Pirate);
    draw_then_discard_two_unless_discarding(g, item, 2, |chars| chars.has_subtype(pirate))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, triggers::equipped_creature_deals_combat_damage_to_player),
            draw_two_then_discard_two_unless_a_pirate,
            "Whenever equipped creature deals combat damage to a player, draw two cards. Then discard two cards unless you discard a Pirate card.",
        ),
        equip(mana("{2}"), "Equip {2}. This ability costs {2} less to activate if you have one or fewer cards in hand.")
            .cost_change(equip_costs_two_less_if_one_or_fewer_cards),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_menace, "Equipped creature gets +2/+2 and has menace."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2 and has menace.").continues(),
    ],
    labels: &["Discard a Pirate card", "Discard two cards"],
    ..oracle::ARM_MOUNTED_ANCHOR
};
